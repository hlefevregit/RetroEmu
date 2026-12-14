use crate::cart::{Cart, ROM_START, ROM_STOP};

pub struct Bus {
    ram: [u8; 0x10000],
    rom: Cart,
    ppu: Ppu
}

impl Bus {
    pub fn new() -> Self {
        Self {
            ram: [0; 0x10000],
            rom: Cart::new(),
        }
    }

    pub fn read_ram(&self, addr: u16) -> u8 {
        match addr {
            ROM_START..=ROM_STOP => {
                self.rom.read_cart(addr)
            },
            VRAM_START..=VRAM_STOP => {
                self.ppu.read_ram(addr);
            },
            _ => {
                let offset = addr - ROM_STOP -1;
                self.ram[offset as usize]
            }
        }
    }

    pub fn write_ram(&mut self, addr: u16, val: u8) {
        match addr {
            ROM_START..=ROM_STOP => {
                self.rom.write_cart(addr, val);
            },
            VRAM_START..=VRAM_STOP => {
                self.ppu.write_vram(addr, val);
            },
            _ => {
                let offset = addr - ROM_STOP -1;
                self.ram[offset as usize] = val;
            }
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom.load_cart(data);
    }
}