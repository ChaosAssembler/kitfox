use either::Either::{Left, Right};

pub(crate) trait TryFlatten:
    Iterator<Item = Result<Self::OkSeq, Self::ErrItem>> + Sized
{
    type OkSeq: IntoIterator;
    type ErrItem;
    fn try_flatten(
        self,
    ) -> impl Iterator<Item = Result<<Self::OkSeq as IntoIterator>::Item, Self::ErrItem>> {
        self.flat_map(|res| match res {
            Ok(it) => Left(it.into_iter().map(Ok)),
            Err(err) => Right([Err(err)].into_iter()),
        })
    }
}
impl<I, OS, E> TryFlatten for I
where
    I: Iterator<Item = Result<OS, E>>,
    OS: IntoIterator,
{
    type OkSeq = OS;
    type ErrItem = E;
}

pub(crate) trait TryFlatMap: Iterator + Sized {
    fn try_flat_map<U, F, E>(self, f: F) -> impl Iterator<Item = Result<U::Item, E>>
    where
        U: IntoIterator,
        F: FnMut(Self::Item) -> Result<U, E>,
    {
        self.map(f).try_flatten()
    }
}
impl<I> TryFlatMap for I where I: Iterator + Sized {}
