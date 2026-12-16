use crate::a::data_shape::DataShape;
use crate::a::report_error::ReportError;
use crate::b::result_error_chain::ResultErrorChain;
use std::string::ToString;

#[test]
fn errors_display_and_are_configuration_errors() {
    let errors = [
        ResultErrorChain::MissingResult,
        ResultErrorChain::NotMaterialized,
        ResultErrorChain::KindMismatch {
            task_kind: "inference",
            found: DataShape::HitList,
        },
        ResultErrorChain::EmbeddingSplit {
            values: 5,
            texts: 2,
        },
        ResultErrorChain::Report(ReportError::MissingSearchParams),
    ];
    for e in &errors {
        assert!(e.is_configuration_error());
        assert!(! e.to_string().is_empty());
    }
    assert!(errors[2].to_string().contains("inference"));
    let split = errors[3].to_string();
    assert!(split.contains('5') && split.contains('2'));
}
