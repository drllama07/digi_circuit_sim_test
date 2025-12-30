use crate::digital_building_blocks::*;

pub mod digital_building_blocks;
fn main() {
    let mut input_a: Wire = Wire::new();
    let mut wire_b: Wire = Wire::new();
    let gate_1: AndGate = AndGate::connect(&mut input_a,&mut wire_b, &mut wire_b);
}
