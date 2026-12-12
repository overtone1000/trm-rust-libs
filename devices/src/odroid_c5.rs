pub const ODROID_C5_GPIO_DEVICE_NAME:&str="gpiochip0";

pub mod pins
{
    use crate::{Pin, Pull};
    
    pub const GPIOX17_SDA0:Pin=Pin::new(3,65,Pull::Down); //GPIOX17, SDA0, Pulldown
    pub const GPIOX18_SCL0:Pin=Pin::new(5,66,Pull::Up); //GPIOX18, SCL0, Pullup
    pub const GPIOD4_PWMB:Pin=Pin::new(7,28,Pull::Down); //GPIOD4, PWMB, Pulldown
    pub const GPIOX12_UART_TXD0:Pin=Pin::new(8,60,Pull::Up); //GPIOX12, UART_TxD0, Pullup
    pub const GPIOX13_UART_RXD0:Pin=Pin::new(10,61,Pull::Up); //GPIOX13, UART_RxD0, Pullup
    pub const GPIOX5:Pin=Pin::new(11,53,Pull::Up); //GPIOX5, Pullup
    pub const GPIOX6:Pin=Pin::new(12,54,Pull::Down); //GPIOX6, PWMA, Pulldown
    pub const GPIOX15_UART_RTS:Pin=Pin::new(13,63,Pull::Up); //GPIOX15, UART_RTS, Pullup
    pub const GPIOX4:Pin=Pin::new(15,52,Pull::Up); //GPIOX4, Pullup
    pub const GPIODV1:Pin=Pin::new(16,30,Pull::Down); //GPIODV1, Pulldown
    pub const GPIODV2_PWMC:Pin=Pin::new(18,31,Pull::Down); //GPIODV2, PWMC, Pulldown
    pub const GPIOX8_SPI_MOSI:Pin=Pin::new(19,56,Pull::Up); //GPIOX8, SPI_MOSI, Pullup
    pub const GPIOX9_SPI_MISO:Pin=Pin::new(21,57,Pull::Up); //GPIOX9, SPI_MISO, Pullup
    pub const GPIOX14_UART_CTS:Pin=Pin::new(22,62,Pull::Up); //GPIOX14, UART_CTS, Pullup
    pub const GPIOX11_SPI_CLK:Pin=Pin::new(23,59,Pull::Up); //GPIOX11, SPI_CLK, Pullup
    pub const GPIOX10_SPI_SS:Pin=Pin::new(24,58,Pull::Up); //GPIOX10, SPI_SS, Pullup
    pub const GPIOX7_PWM_F:Pin=Pin::new(26,55,Pull::Up); //GPIOX7, PWM_F, Pullup
    pub const GPIOD3_SDA1:Pin=Pin::new(27,27,Pull::Up); //GPIOD3, SDA1, Pullup
    pub const GPIOD2_SCL1:Pin=Pin::new(28,26,Pull::Up); //GPIOD2, SCL1, Pullup
    pub const GPIOH4_SPDIF_OUT:Pin=Pin::new(29,40,Pull::Down); //GPIOH4, SPDIF_OUT, Pulldown
    pub const GPIOH5:Pin=Pin::new(31,41,Pull::Down); //GPIOH5, Pulldown
    pub const GPIOX2:Pin=Pin::new(32,32,Pull::Up); //GPIOX2, Pullup
    pub const GPIOX0:Pin=Pin::new(33,48,Pull::Up); //GPIOX0, Pullup
    pub const GPIOX1:Pin=Pin::new(35,49,Pull::Up); //GPIOX1, Pullup
    pub const GPIOX3:Pin=Pin::new(36,51,Pull::Up); //GPIOX3, Pullup
}