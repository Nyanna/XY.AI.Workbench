use crate::a::workspace::Workspace;

impl Workspace {
    pub(crate) fn len(&self) -> u32 {
        self.end - self.start
    }
}
