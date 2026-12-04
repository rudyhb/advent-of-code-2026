use crate::shared::context::DayContext;

pub trait TDay {
    fn prepare(&self, _context: &mut DayContext) {}
    fn run(&self, context: DayContext) -> anyhow::Result<()>;
    fn boxed(self) -> Box<dyn TDay>
    where
        Self: Sized + 'static,
    {
        Box::new(self)
    }
}
