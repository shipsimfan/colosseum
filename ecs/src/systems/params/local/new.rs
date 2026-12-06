use crate::Local;

impl<'a, T: 'static> Local<'a, T> {
    /// Create a new [`Local`] reference
    pub(crate) fn new(value: &'a mut T) -> Local<'a, T> {
        Local { value }
    }
}
