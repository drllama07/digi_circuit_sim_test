
#[derive(Debug)]
pub struct Wire {
    state: bool
}
impl Wire {
    pub fn new() -> Self {
        Self{state: false}
    }

    pub fn set(&mut self, value: bool) {
        self.state = value
    }

    pub fn toggle(&mut self) {
        self.state = !self.state
    }

    pub fn get_state(&self) -> bool {
        self.state
    }
}


#[derive(Debug)]
pub struct AndGate<'a> {
    input_a: &'a mut Wire,
    input_b: &'a mut Wire,
    output: &'a mut Wire
}

impl<'a> AndGate<'a> {
    pub fn output(&'a self) -> bool {
        return self.input_a.get_state() && self.input_b.get_state();
    }

    pub fn connect(input_a: &'a mut Wire, input_b: &'a mut Wire, output: &'a mut Wire ) -> Self {
        AndGate { input_a, input_b, output}
    }
}

#[derive(Debug)]
pub struct OrGate<'a> {
    input_a: &'a mut Wire,
    input_b: &'a mut Wire,
    output: &'a mut Wire
}

impl<'a> OrGate<'a> {
    pub fn output(&self) -> bool {
        return self.input_a.get_state() || self.input_b.get_state();
    }
}

#[derive(Debug)]
pub struct Inverter<'a> {
    input_a: &'a mut Wire,
    output: &'a mut Wire,
}

impl<'a> Inverter<'a> {
    pub fn output(&self) -> bool {
        return !self.input_a.get_state();
    }
}



pub enum Gates<'a> {
    AndGate(AndGate<'a>),
    OrGate(OrGate<'a>),
    Inverter(Inverter<'a>)
}


