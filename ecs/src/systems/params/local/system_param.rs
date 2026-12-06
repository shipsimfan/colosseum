use crate::{Local, SystemParam, SystemParamState, UnsafeWorldCell, World, WorldAccess};

impl<'res, T: 'static + Default> SystemParam for Local<'res, T> {
    type Item<'world, 'state> = Local<'state, T>;
    type State = LocalState<T>;

    fn create_state(_: &mut World) -> Self::State {
        LocalState(T::default())
    }

    fn access(_: &mut WorldAccess) {}

    unsafe fn retrieve<'world, 'state>(
        state: &'state mut Self::State,
        _: UnsafeWorldCell<'world>,
    ) -> Self::Item<'world, 'state> {
        Local::new(&mut state.0)
    }
}

pub struct LocalState<T>(T);

impl<T: 'static> SystemParamState for LocalState<T> {}
