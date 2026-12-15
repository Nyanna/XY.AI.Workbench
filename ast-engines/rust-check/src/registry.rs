use crate::rule::Rule;
use crate::rules::compile_time_assertion::CompileTimeAssertion;
use crate::rules::file_name::FileName;
use crate::rules::import_alias::ImportAlias;
use crate::rules::import_header::ImportHeader;
use crate::rules::layer_declarations::LayerDeclarations;
use crate::rules::layer_direction::LayerDirection;
use crate::rules::layer_directories::LayerDirectories;
use crate::rules::nested_test_cfg::NestedTestCfg;
use crate::rules::non_leaf::NonLeaf;
use crate::rules::production_test_attribute::ProductionTestAttribute;
use crate::rules::public_api::PublicApi;
use crate::rules::qualified_path::QualifiedPath;
use crate::rules::rust_syntax::RustSyntax;
use crate::rules::target_arch::TargetArch;
use crate::rules::test_logging::TestLogging;
use crate::rules::test_module_footer::TestModuleFooter;
use crate::config::Config;
pub(crate) fn rules(config: &Config) -> Result<Vec<&'static dyn Rule>, String> {
    let registered: &[(&str, &'static dyn Rule)] = &[
        ("rust-syntax", &RustSyntax),
        ("nested-test-cfg", &NestedTestCfg),
        ("test-module-footer", &TestModuleFooter),
        ("production-test-attribute", &ProductionTestAttribute),
        ("file-name", &FileName),
        ("non-leaf", &NonLeaf),
        ("compile-time-assertion", &CompileTimeAssertion),
        ("import-alias", &ImportAlias),
        ("import-header", &ImportHeader),
        ("qualified-path", &QualifiedPath),
        ("target-arch", &TargetArch),
        ("test-logging", &TestLogging),
        ("public-api", &PublicApi),
        ("layer-directories", &LayerDirectories),
        ("layer-declarations", &LayerDeclarations),
        ("layer-direction", &LayerDirection),
    ];
    for name in &config.disabled_rules {
        if !registered.iter().any(|&(registered, _)| registered == name.as_str()) {
            return Err(format!("unknown disabled rule `{name}`"));
        }
    }
    Ok(
        registered
            .iter()
            .copied()
            .filter(|(name, _)| {
                !config.disabled_rules.iter().any(|disabled| disabled.as_str() == *name)
            })
            .map(|(_, rule)| rule)
            .collect(),
    )
}
