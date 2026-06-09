pub trait AggregateRoot {
    type Id;

    fn id(&self) -> &Self::Id;
}