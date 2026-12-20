pub mod odroid_c5;

#[derive(PartialEq,Eq,Debug)]
pub enum Pull
{
    Down,
    Up
}


#[derive(PartialEq,Eq,Debug)]
pub struct Pin{
    pub header_pin:u32,
    pub gpio_line:u32,
    pub pull:Pull
}

impl Pin
{
    pub const fn new(header_pin:u32, gpio_line:u32, pull:Pull)->Pin{Pin{header_pin,gpio_line,pull}}
}