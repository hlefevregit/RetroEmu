const HBLANK_LEN: usize = 204;
const VBLANK_LEN: usize = 456;
const OAM_READ_LEN: usize = 80;
const VRAM_READ_LEM: usize = 172;

const VBLANK_LINE_START: u8 = 143;
const VBLANK_LINE_STOP: u8  = VBLANK_LINE_START + 10;

#[derive(PartialEq, Clone, Copy)]
pub enum LcdModType {
	HBLANK,
	VBLANK,
	OAMReadMode,
	VRAMReadMode,
}

#[derive(PartialEq)]
pub enum LcdResults {
	NoAction,
	RenderFrame,
}

impl LcdModType {
	pub fn get_idx(&self) -> u8 {
		match *self {
			LcdModType::HBLANK => { 0 }, 
			LcdModType::VBLANK => { 1 }, 
			LcdModType::OAMReadMode => { 2 }, 
			LcdModType::VRAMReadMode => { 3 }, 
		}
	}
}

pub struct Lcd {
	mode: LcdModType,
	cycles: usize,
	line: u8,
}

impl Lcd {
	pub fn new() -> Self {
		Self {
			mode: LcdModType::HBLANK,
			cycles: 0,
			line: 0,
		}
	}

	pub fn get_line(&self) -> u8 {
		self.line
	}

	pub fn get_mode(&self) -> LcdModType {
		self.mode
	}

	pub fn step(&mut self, m_cycles: u8) -> LcdResults {
		self.cycles += 4 * m_cycles as usize;
		let mut result = LcdResults::NoAction;

		match self.mode {
			LcdModeType::HBLANK => {
				if self.cycles >= HBLANK_LEN {
					self.cycles -= HBLANK_LEN;
					self.line += 1;

					if self.line == VBLANK_LINE_START {
						self.mode = LcdModeType::VBLANK;
						result = LcdResults::RenderFrame;
					} else {
						seld.mode = LcdModeType::OAMReadMode;
					}
				}
			},
			LcdModeType::VBLANK => {
				if self.cycles >= VBLANK_LEN {
					self.cycles -= VBLANK_LEN;
					self.line += 1;

					if self.line > VBLANK_LINE_END {
						self.mode = LcdModeType::OAMReadMode;
						self.line = 0;
					}
				}
			},
			LcdModeType::OAMReadMode => {
				if self.cycles >= OAM_READ_LEN {
					self.cycles -= OAM_READ_LEN;
					self.mode = LcdModeType::VRAMReadMode;
				}
			},
			LcdModeType::VRAMReadMode => {
				if self.cycles >= VRAM_READ_LEN {
					self.cycles -= VRAM_READ_LEN;
					self.mode = LcdModeType::HBLANK;
				}
			},
		}
		return result;
	}
}
