use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use super::*;
struct Script {
    fast_error: f64,
}
impl Measure for Script {
    fn deviation(&self, combo: &Combination) -> Result<DeviationOutcome, MeasureError> {
        let fast = combo.values.get(KERNEL).unwrap().as_str() == FP32;
        Ok(DeviationOutcome::Measured {
            deviation: if fast { self.fast_error } else { 0.0 },
            validity: Validity {
                kind: ValidityKind::Valid,
                text: String::new(),
            },
        })
    }
    fn time_probe(&self, combo: &Combination) -> Result<TimeProbe, MeasureError> {
        let fast = combo.values.get(KERNEL).unwrap().as_str() == FP32;
        Ok(TimeProbe::Time(if fast { 100.0 } else { 400.0 }))
    }
}
fn scorerCpu() -> (PathBuf, CpuScoringCalibration) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir()
        .join(format!("resident-score-{}-{now}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    let model = ModelDescriptor::e5_small_default(&path, DTypeD::F16);
    for file in model.weight_paths.iter().chain(std::iter::once(&model.config_path)) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, []).unwrap();
    }
    let cache = path.join("calibration");
    let registry = Arc::new(CpuKernelRegister::new());
    (path, CpuScoringCalibration::new(cache, Arc::new(model), registry).unwrap())
}
fn install(scorer: &CpuScoringCalibration, fast_error: f64, tie: bool) {
    scorer
        .state
        .activate(|fingerprint| {
            let mut capabilities = CapabilitySet::new();
            capabilities.add(KERNEL, FP32);
            capabilities.add(KERNEL, COMPENSATED);
            let mut record = calibrate_record(
                    &CalibrationRequest {
                        fingerprint: fingerprint.clone(),
                        model: (*scorer.model).clone(),
                        capabilities,
                        backend: Arc::new(
                            MeasureBackend::new(Arc::new(Script { fast_error })),
                        ),
                        config: CalibrationConfig {
                            max_deviation: MAX_DEVIATIONCpu,
                            full_product: true,
                            backoff: Duration::ZERO,
                            ..CalibrationConfig::default()
                        },
                    },
                )
                .map_err(|error| error.to_string())?;
            if tie {
                assert_eq!(record.profiles.len(), 2);
                record.profiles[1].position = Precision::new(254);
            }
            record
                .profiles
                .push(PrecisionProfile {
                    position: Precision::new(127),
                    config: [(KERNEL.into(), "incompatible_kernel".into())]
                        .into_iter()
                        .collect(),
                });
            Ok(record)
        })
        .unwrap();
}
#[test]
fn wishes_dispatch_two_registered_kernels_and_ties_prefer_precision() {
    let (path, scorer) = scorerCpu();
    install(&scorer, MAX_DEVIATIONCpu / 2.0, true);
    let fast = scorer.select(Precision::FASTEST).unwrap();
    let precise = scorer.select(Precision::MOST_PRECISE).unwrap();
    assert_eq!(fast.name, FP32);
    assert_eq!(precise.name, COMPENSATED);
    assert_eq!(fast.eligible, 2);
    assert_eq!(precise.eligible, 2);
    assert_eq!(scorer.select(Precision::new(127)).unwrap().name, COMPENSATED);
    assert!(! Arc::ptr_eq(& fast.kernel, & precise.kernel));
    let query = [0.75, -0.5, 0.25, 0.5];
    let rows = [1.0, 0.5, 0.25, -0.5, 0.25, 1.0, -0.5, 0.0];
    for dispatch in [fast, precise] {
        let mut output = [f32::NAN; 2];
        dispatch.kernel.score(&query, &rows, query.len(), &mut output);
        for (score, row) in output.into_iter().zip(rows.chunks_exact(query.len())) {
            assert!((score - cosine_wide(& query, row)).abs() <= MAX_DEVIATIONCpu as f32);
        }
    }
    fs::remove_dir_all(path).unwrap();
}
#[test]
fn a_fast_kernel_over_tolerance_is_not_dispatchable() {
    let (path, scorer) = scorerCpu();
    install(&scorer, MAX_DEVIATIONCpu * 2.0, false);
    for wish in [Precision::FASTEST, Precision::MOST_PRECISE] {
        let selected = scorer.select(wish).unwrap();
        assert_eq!(selected.eligible, 1);
        assert_eq!(selected.name, COMPENSATED);
        assert_ne!(selected.position, Precision::FASTEST);
    }
    fs::remove_dir_all(path).unwrap();
}
