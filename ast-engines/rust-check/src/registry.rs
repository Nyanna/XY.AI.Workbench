use crate::rule::Rule;
use crate::rules::compile_time_assertion::CompileTimeAssertion;
use crate::rules::file_name::FileName;
use crate::rules::import_alias::ImportAlias;
use crate::rules::layer_declarations::LayerDeclarations;
use crate::rules::layer_direction::LayerDirection;
use crate::rules::layer_directories::LayerDirectories;
use crate::rules::nested_test_cfg::NestedTestCfg;
use crate::rules::non_leaf::NonLeaf;
use crate::rules::public_api::PublicApi;
use crate::rules::rust_syntax::RustSyntax;
use crate::rules::test_module_footer::TestModuleFooter;

pub(crate) fn rules() -> &'static [&'static dyn Rule] {
    &[
        &RustSyntax,
        &NestedTestCfg,
        &TestModuleFooter,
        &FileName,
        &NonLeaf,
        &CompileTimeAssertion,
        &ImportAlias,
        &PublicApi,
        &LayerDirectories,
        &LayerDeclarations,
        &LayerDirection,
    ]
}
