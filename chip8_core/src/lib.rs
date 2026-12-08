use rand::random;

const	FONTSET_SIZE: usize = 80;

const FONTSET: [u8; FONTSET_SIZE] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80  // F
];


pub const	SCREEN_WIDTH: usize = 64;
pub const	SCREEN_HEIGHT: usize = 32;

const		RAM_SIZE: usize = 4096;
const		NUM_REGS: usize = 16;
const		STACK_SIZE: usize = 16;
const		NUM_KEYS: usize = 16;

const		START_ADDR: u16 = 0x200; // 512


pub struct Emu {
	pc: u16, // program counter of 16 bits
	ram: [u8; RAM_SIZE], // 4096 octets of ram
	screen: [bool; SCREEN_WIDTH * SCREEN_HEIGHT], 
	v_reg: [u8; NUM_REGS], // 16 * 8bits registers
	i_reg: u16, // one 16 bits register called I
	stack: [u16; STACK_SIZE], // a 16 bits stack in LIFO (last in first out)
	sp: u16, // stack pointer
	keys: [bool; NUM_KEYS], // on off on 16 keys
	dt: u8, // delay timer : system typical timer
	st: u8, // sound timer
}

impl Default for Emu {
    fn default() -> Self {
        Self::new()
    }
}

impl Emu {
	pub fn new() -> Self {
		let mut new_emu = Self {
			pc: START_ADDR,
			ram: [0; RAM_SIZE],
			screen: [false; SCREEN_WIDTH * SCREEN_HEIGHT],
			v_reg: [0; NUM_REGS],
			i_reg: 0,
			stack: [0; STACK_SIZE],
			sp: 0,
			keys: [false; NUM_KEYS],
			dt: 0,
			st: 0,
		};

		new_emu.ram[..FONTSET_SIZE].copy_from_slice(&FONTSET);
		new_emu
	}

	fn push(&mut self, val: u16) {
		self.stack[self.sp as usize] = val;
		self.sp += 1;
	}

	fn pop(&mut self) -> u16 {
		self.sp -= 1;
		self.stack[self.sp as usize]
	}

	pub fn tick(&mut self) -> bool {
		// FETCH
		let op = self.fetch();
		// DECODE
		self.execute(op);
		(op & 0xF000) == 0xD000
	}

	fn fetch(&mut self) -> u16 {
		let higher_byte = self.ram[self.pc as usize] as u16;
		let lower_byte = self.ram[(self.pc + 1) as usize] as u16;
		let op = (higher_byte << 8) | lower_byte;
		self.pc += 2;
		op
	}

	fn execute(&mut self, op: u16) {
		let digit1 = (op & 0xF000) >> 12;
		let digit2 = (op & 0x0F00) >> 8;
		let digit3 = (op & 0x00F0) >> 4;
		let digit4 = op & 0x000f;

		match (digit1, digit2, digit3, digit4) {

			// NOP
			(0, 0, 0, 0) => (),

			// CLS (clear screen so we need to reset the screen buf)
			(0, 0, 0xE, 0) => {
				self.screen = [false; SCREEN_WIDTH * SCREEN_HEIGHT];
			},

			// RET (return from subroutine [like a function return])
			(0, 0, 0xE, 0xE) => {
				let ret_addr = self.pop();
				self.pc = ret_addr;
			},

			// 1NNN Or JMP NNN (jump instruction like in asm)
			(1, _, _, _) => {
				let nnn = op & 0xFFF;
				self.pc = nnn;
			},

			// 2MMM or Call Subroutine (opposite of return from subroutine)
			(2, _, _, _) => {
				let nnn = op & 0xFFF;
				self.push(self.pc);
				self.pc = nnn;
			},

			// 3XNN or SKip next if VX = NN
			(3, _, _, _) => {
				let x = digit2 as usize;
				let nn = (op & 0xFF) as u8;
				if self.v_reg[x] == nn {
					self.pc += 2;
				}
			},

			// 4XNN or Skip next if VX != NN
			(4, _, _, _) => {
				let x = digit2 as usize;
				let nn = (op & 0xFF) as u8;
				if self.v_reg[x] != nn {
					self.pc += 2;
				}
			},

			// 5XY0 or Skip next if VX == VY
			(5, _, _, 0) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				if self.v_reg[x] == self.v_reg[y] {
					self.pc += 2;
				}
			},

			// 6XNN or VX = NN
			(6, _, _, _) => {
				let x = digit2 as usize;
				let nn = (op & 0xFF) as u8;
				self.v_reg[x] = nn;
			},

			// 7XNN Or VX += NN
			(7, _, _, _) => {
				let x = digit2 as usize;
				let nn = (op & 0xFF) as u8;
				self.v_reg[x] = self.v_reg[x].wrapping_add(nn);
			},

			// 8XY0 or VX = VY
			(8, _, _, 0) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				self.v_reg[x] = self.v_reg[y];
			},

			// 8XY1 VX OR VY
			(8, _, _, 1) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				self.v_reg[x] |= self.v_reg[y];
				self.v_reg[0xF] = 0;
			},

			// 8XY2 VX AND VY
			(8, _, _, 2) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				self.v_reg[x] &= self.v_reg[y];
				self.v_reg[0xF] = 0;
			},

			// 8XY3 VX XOR VY
			(8, _, _, 3) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				self.v_reg[x] ^= self.v_reg[y];
				self.v_reg[0xF] = 0;

			},

			// 8XY4 Or VX += VY
			(8, _, _, 4) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				
				let (new_vx, carry) = self.v_reg[x].overflowing_add(self.v_reg[y]);
				let new_vf = if carry { 1 } else { 0 };

				self.v_reg[x] = new_vx;
				self.v_reg[0xF] = new_vf; // Register of flags

			},

			// 8XY5 Or VX -= VY
			(8, _, _, 5) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				
				let (new_vx, borrow) = self.v_reg[x].overflowing_sub(self.v_reg[y]);
				let new_vf = if borrow { 0 } else { 1 };

				self.v_reg[x] = new_vx;
				self.v_reg[0xF] = new_vf; // Register of flags

			},

			// 8XY6 Or VX >> = 1
			(8, _, _, 6) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				let vy = self.v_reg[y];
				self.v_reg[x] = vy >> 1;
				self.v_reg[0xF] = vy & 1; // Register of flags

			},

			// 8XY7 Or VX = VY - VX
			(8, _, _, 7) => {
				let x = digit2 as usize;
				let y = digit3 as usize;

				let (new_vx, borrow) = self.v_reg[y].overflowing_sub(self.v_reg[x]);
				let new_vf = if borrow { 0 } else { 1 };

				self.v_reg[x] = new_vx;
				self.v_reg[0xF] = new_vf; // Register of flags

			},

			// 8XYE Or VX <<= 1
			(8, _, _, 0xE) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				let vy = self.v_reg[y];
				self.v_reg[x] = vy << 1;
				self.v_reg[0xF] = (vy >> 7) & 1;

			},

			// 9XY0 Or Skip if VX !- VY
			(9, _, _, 0) => {
				let x = digit2 as usize;
				let y = digit3 as usize;
				if self.v_reg[x] != self.v_reg[y] {
					self.pc += 2;
				}				

			},

			// ANNN Or I = NNN
			(0xA, _, _, _) => {
				let nnn = op & 0xFFF;
				self.i_reg = nnn;
			},

			// BNNN Or Jump to V0 + NNN
			(0xB, _, _, _) => {
				let nnn = op & 0xFFF;
				self.pc = (self.v_reg[0] as u16) + nnn
			},

			// CXNN Or VX = rand() & NN
			(0xC, _, _, _) => {
				let x = digit2 as usize;
				let nn = (op & 0xFF) as u8;
				let rng: u8 = random();
				self.v_reg[x] = rng & nn;
			},

			// DXYN Or Draw Sprite
			(0xD, _, _, _) => {
				// La position de départ fait le tour de l'écran...
				let x_coord = self.v_reg[digit2 as usize] as usize % SCREEN_WIDTH;
				let y_coord = self.v_reg[digit3 as usize] as usize % SCREEN_HEIGHT;
				let num_rows = digit4 as usize;

				let mut flipped = false;

				for y_line in 0..num_rows {
					let y = y_coord + y_line;
					if y >= SCREEN_HEIGHT {
						break; // ...mais les lignes qui sortent en bas sont coupées
					}

					let addr = self.i_reg as usize + y_line;
					let pixels = self.ram[addr];

					for x_line in 0..8 {
						let x = x_coord + x_line;
						if x >= SCREEN_WIDTH {
							break; // ...et les colonnes qui sortent à droite aussi
						}

						if (pixels & (0b1000_0000 >> x_line)) != 0 {
							let idx = x + SCREEN_WIDTH * y;
							flipped |= self.screen[idx];
							self.screen[idx] ^= true;
						}
					}
				}

				self.v_reg[0xF] = if flipped { 1 } else { 0 };
			},

			// EX9E Or Skip if key pressed
			(0xE, _, 9, 0xE) => {
				let x = digit2 as usize;
				let vx = self.v_reg[x];
				let key = self.keys[vx as usize];
				if key {
					self.pc += 2;
				}
			},

			// EXA1 or Skip if not pressed
			(0xE, _, 0xA, 1) => {
				let x = digit2 as usize;
				let vx = self.v_reg[x];
				let key = self.keys[vx as usize];
				if !key {
					self.pc += 2;
				}
			},

			// FX07 or VX = dr
			(0xF, _, 0, 7) => {
				let x = digit2 as usize;
				self.v_reg[x] = self.dt;
			},

			// FX0A or Wait for key pressed
			(0xF, _, 0, 0xA) => {
				let x = digit2 as usize;
				let mut pressed = false;
				for i in 0..self.keys.len() {
					if self.keys[i] {
						self.v_reg[x] = i as u8;
						pressed = true;
						break;
					}
				}
				if !pressed {
					// redo opcode
					self.pc -= 2;
				}
			},

			// FX15 Or dt = VX
			(0xF, _, 1, 5) => {
				let x = digit2 as usize;
				self.dt = self.v_reg[x];
			},

			// FX18 ot st = VX
			(0xF, _, 1, 8) => {
				let x = digit2 as usize;
				self.st = self.v_reg[x];
			},
			
			// FX1E Or I += VX
			(0xF, _, 1, 0xE) => {
				let x = digit2 as usize;
				let vx = self.v_reg[x] as u16;
				self.i_reg = self.i_reg.wrapping_add(vx);
			},

			// FX29 Or Set I to Font Address
			// char ----- Ram addr
			// 0          0
			// 1          5
			// 2          10
			// 3          15
			// ...        ...
			// E (14)     70
			// F (15)     75
			(0xF, _, 2, 9) => {
				let x = digit2 as usize;
				let c = self.v_reg[x] as u16;
				self.i_reg = c * 5;
			},

			// FX33 Or I = Binary code decimal of VX
			(0xF, _, 3, 3) => {
				let x = digit2 as usize;
				let vx = self.v_reg[x] as f32;

				// fetch the hindreds digit by dividing by 100 and tossing the decimal
				let hundreds = (vx / 100.0).floor() as u8;
				// same with the tens
				let tens = ((vx / 10.0) % 10.0).floor() as u8;
				// and so for the ones
				let ones = (vx % 10.0) as u8;

				self.ram[self.i_reg as usize] = hundreds;
				self.ram[(self.i_reg + 1) as usize] = tens;
				self.ram[(self.i_reg + 2) as usize] = ones;

			},

			// FX55 Or Store V0 - VX into I
			(0xF, _, 5, 5) => {
				let x = digit2 as usize;
				let i = self.i_reg as usize;
				for idx in 0..=x {
					self.ram[i + idx] = self.v_reg[idx];
				}
				self.i_reg += (x + 1) as u16;
			},

			// FX65 Or Load I intot v0 - VX
			(0xF, _, 6, 5) => {
				let x = digit2 as usize;
				let i = self.i_reg as usize;
				for idx in 0..=x {
					self.v_reg[idx] = self.ram[i + idx];
				}
				self.i_reg += (x + 1) as u16;

			},

			(_, _, _, _) => unimplemented!("Unimplemented opcode: {}", op),

		}
	}


	pub fn get_display(&self) -> &[bool] {
		&self.screen
	}

	pub fn keypress(&mut self, idx: usize, pressed: bool) {
		self.keys[idx] = pressed;
	}

	pub fn load(&mut self, data: &[u8]) {
		let start = START_ADDR as usize;
		let end = (START_ADDR as usize) + data.len();
		self.ram[start..end].copy_from_slice(data);
	}



	pub fn tick_timers(&mut self) {
		if self.dt > 0 {
			self.dt -= 1;
		}

		if self.st > 0 {
			if self.st == 1 {
				// BEEP
			}
			self.st -= 1;
		}
	}

}
