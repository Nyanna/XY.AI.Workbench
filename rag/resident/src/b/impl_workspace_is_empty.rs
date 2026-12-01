use crate::a::workspace::Workspace;

impl Workspace {
    pub(crate) fn is_empty(&self) -> bool {
        self.start == self.end
    }
}
