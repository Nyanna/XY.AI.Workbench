use crate::g::task_spec::TaskSpec;
use std::string::ToString;

pub(crate) fn foreign_spec() -> TaskSpec {
    TaskSpec::Other {
        kind: "ocr".to_string(),
    }
}
