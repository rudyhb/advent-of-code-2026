use input::Input;

mod input;

pub struct DayContext {
    pub debug: Option<usize>,
    input: anyhow::Result<Input>,
    input_debug: Vec<Input>,
}

impl DayContext {
    pub fn new(day: u8) -> Self {
        Self {
            debug: None,
            input: Input::new(day),
            input_debug: vec![],
        }
    }
    pub fn input(&self) -> &str {
        if let Some(debug) = self.debug {
            self.input_debug
                .get(debug)
                .map(|i| i.as_ref())
                .expect("invalid debug input")
        } else {
            let input = self.input.as_ref().expect("missing input file");
            input.as_ref()
        }
    }
    #[cfg(debug_assertions)]
    pub fn debug_inputs(&self) -> Vec<&str> {
        self.input_debug.iter().map(|i| i.as_ref()).collect()
    }
    #[allow(dead_code)]
    pub fn set_debug(&mut self, debug: usize) {
        self.debug = Some(debug);
    }
    pub fn set_input_debug(&mut self, input: impl Iterator<Item = &'static str>) {
        self.input_debug = input.map(Input::new_debug).collect();
    }
}
