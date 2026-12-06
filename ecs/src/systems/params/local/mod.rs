mod deref;
mod new;
mod system_param;

/// A local parameter accessible only within the current system
pub struct Local<'a, T> {
    /// The mutable reference to the local value
    value: &'a mut T,
}
