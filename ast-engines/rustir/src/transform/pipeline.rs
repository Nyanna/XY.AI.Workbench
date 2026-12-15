use crate::error::RustirResult;
use crate::ir::Project;

pub trait Transform {
    fn name(&self) -> &str;
    fn apply(&self, project: &mut Project) -> RustirResult<()>;
}

pub fn apply_all(project: &mut Project, transforms: &[Box<dyn Transform>]) -> RustirResult<()> {
    for transform in transforms {
        transform.apply(project)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "test/pipeline.rs"]
mod tests;
