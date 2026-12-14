use crate::cpu::Regs::D;
use crate::cpu::*;
use crate::utils::*;


const OPCODES: [fn(&mut Cpu) -> u8; 256] = [
//	0x00,		0x01,		0x02,		0x03,		0x04,		0x05,		0x06,		0x07,		0x08,		0x09,		0x0A,		0x0B,		0x0C,		0x0D,		0x0E,		0x0F
	nop, 		ld_bcu16,	ld_bca,		inc_bc,		inc_b,		dec_b,		ld_bu8,		rlca,		ld_u16sp,	add_hlbc,	ld_abc,		dec_bc,		inc_c,		dec_c,		ld_cu8,		rrca,		// 0x00
	stop,		ld_deu16,	ld_dea,		inc_de,		inc_d,		dec_d,		ld_du8,		rla, 		jr_i8,		add_hlde,	ld_ade,		dec_de,		inc_e,		dec_e,		ld_eu8,		rra,		// 0x10
	jr_nzi8,	ld_hlu16,	ld_hlpa,	inc_hl16,	inc_h,		dec_h,		ld_hu8,		daa, 		jr_zi8,		add_hlhl,	ld_ahlp,	dec_hl16,	inc_l,		dec_l,		ld_lu8,		cpl,		// 0x20
	jr_nci8,	ld_spu16,	ld_hlma,	inc_sp,		inc_hl8,	dec_hl8,	ld_hlu8,	scf, 		jr_ci8,		add_hlsp,	ld_ahlm,	dec_sp,		inc_a,		dec_a,		ld_au8,		ccf,		// 0x30
	ld_bb,		ld_bc,		ld_bd,		ld_be,		ld_bh,		ld_bl,		ld_bhl,		ld_ba,		ld_cb,		ld_cc,		ld_cd,		ld_ce,		ld_ch,		ld_cl,		ld_chl,		ld_ca,		// 0x40
	ld_db,		ld_dc,		ld_dd,		ld_de,		ld_dh,		ld_dl,		ld_dhl,		ld_da,		ld_eb,		ld_ec,		ld_ed,		ld_ee,		ld_eh,		ld_el,		ld_ehl,		ld_ea,		// 0x50
	ld_hb,		ld_hc,		ld_hd,		ld_he,		ld_hh,		ld_hl,		ld_hhl,		ld_ha,		ld_lb,		ld_lc,		ld_ld,		ld_le,		ld_lh,		ld_ll,		ld_lhl,		ld_la,		// 0x60
	ld_hlb,		ld_hlc,		ld_hld,		ld_hle,		ld_hlh,		ld_hll,		halt,		ld_hla,		ld_ab,		ld_ac,		ld_ad,		ld_ae,		ld_ah,		ld_al,		ld_ahl,		ld_aa,		// 0x70
	add_ab,		add_ac,		add_ad,		add_ae,		add_ah,		add_al,		add_ahl, 	add_a,		adc_ab,		adc_ac,		adc_ad,		adc_ae,		adc_ah,		adc_al, 	adc_ahl,	adc_aa,		// 0x80
	sub_ab,		sub_ac,		sub_ad,		sub_ae,		sub_ah,		sub_al,		sub_ahl, 	sub_a,		sbc_ab,		sbc_ac,		sbc_ad,		sbc_ae,		sbc_ah,		sbc_al,		sbc_ahl,	sbc_aa,		// 0x90
	and_ab,		and_ac,		and_ad,		and_ae,		and_ah,		and_al,		and_ahl, 	and_a,		xor_ab,		xor_ac,		xor_ad,		xor_ae,		xor_ah,		xor_al, 	xor_ahl,	xor_aa,		// 0xA0
	or_ab,		or_ac,		or_ad,		or_ae,		or_ah,		or_al,		or_ahl, 	or_a,		cp_ab,		cp_ac,		cp_ad,		cp_ae,		cp_ah,		cp_al,		cp_ahl,		cp_aa,		// 0xB0
	ret_nz,		pop_bc,		jp_nzu16,	jp_u16,		call_nzu16,	push_bc,	add_au8,	rst_00h,	ret_z,		ret,		jp_zu16,	prefix_cb,	call_zu16,	call_u16,	adc_au8,	rst_08h,	// 0xC0
	ret_nc,		pop_de,		jp_ncu16,	illegal,	call_ncu16,	push_de,	sub_au8,	rst_10h,	ret_c,		reti,		jp_cu16,	illegal,	call_cu16,	illegal,	sbc_au8,	rst_18h,	// 0xD0
	ld_ffu8_a,	pop_hl,		ld_ffc_a,	illegal,	illegal,	push_hl,	and_au8,	rst_20h,	add_spi8,	jp_hl,		ld_u16a,	illegal,	illegal,	illegal,	xor_au8,	rst_28h,	// 0xE0
	ld_a_ffu8,	pop_af,		ld_a_ffc,	di,			illegal,	push_af,	or_au8,		rst_30h,	ld_hlspi8,	ld_sphl,	ld_au16,	ei,			illegal,	illegal,	cp_au8,		rst_38h,	// 0xF0
];


pub fn execute(cpu: &mut Cpu) -> u8 {
	let op_index = cpu.fetch();
	
	OPCODES[op_index as usize](cpu)
}

// ILLEGAL
// ========
// 0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD
// These opcodes don't exist on the Game Boy: real hardware locks up.
fn illegal(cpu: &mut Cpu) -> u8 {
	panic!("illegal opcode at {:#06X}", cpu.pc.wrapping_sub(1));
}

fn prefix_cb(cpu: &mut Cpu) -> u8 {
	let cb_index = cpu.fetch();
	execute_cb(cpu, cb_index)
}

fn get_cb_reg(op: u8) -> Regs {
	match op & 0b111 {
		0 => { Regs::B },
		1 => { Regs::C },
		2 => { Regs::D },
		3 => { Regs::E },
		4 => { Regs::H },
		5 => { Regs::L },
		6 => { Regs::HL },
		7 => { Regs::A },
		_ => unreachable!()
	}
}

fn execute_cb(cpu: &mut Cpu, op: u8) -> u8 {
    // 0x00-0x07 -> RLC
    // 0x08-0x0F -> RRC
    // 0x10-0x17 -> RL
    // 0x18-0x1F -> RR
    // 0x20-0x27 -> SLA
    // 0x28-0x2F -> SRA
    // 0x30-0x37 -> SWAP
    // 0x38-0x3F -> SRL
    // 0x40-0x7F -> BIT
    // 0x80-0xBF -> RES
    // 0xC0-0xFF -> SET

	let cb_reg = get_cb_reg(op);
	let mut ret = if cb_reg == Regs::HL { 4 } else { 2 };
	match op {
		0x00..=0x07 => { cpu.rotate_left(cb_reg, false); },
		0x08..=0x0F => { cpu.rotate_right(cb_reg, false); },
		0x10..=0x17 => { cpu.rotate_left(cb_reg, true); },
		0x18..=0x1F => { cpu.rotate_right(cb_reg, true); },
		0x20..=0x27 => { cpu.shift_left(cb_reg); },
		0x28..=0x2F => { cpu.shift_right(cb_reg, true); },
		0x30..=0x37 => { cpu.swap_bits(cb_reg); },
		0x38..=0x3F => { cpu.shift_right(cb_reg, false); },
		0x40..=0x7F => {
			let bit = (op & 0b111000) >> 3;
			cpu.test_bit(cb_reg, bit);
			if cb_reg == Regs::HL { ret = 3; }
		},
		0x80..=0xBF => {
			let bit = (op & 0b111000) >> 3;
			cpu.write_bit(cb_reg, bit, false);
		},
		0xC0..=0xFF => {
			let bit = (op & 0b111000) >> 3;
			cpu.write_bit(cb_reg, bit, true);
		},
	}
	ret
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- INC AND DEC ----------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/


// NOP
// ===
// 0x00
fn nop(_cpu: &mut Cpu) -> u8 {
	1
}

// INC BC
// ======
// 0x03
fn inc_bc(cpu: &mut Cpu) -> u8 {
	cpu.inc_r16(Regs16::BC);
	2
}

// DEC BC
// ======
// 0x0B
fn dec_bc(cpu: &mut Cpu) -> u8 {
	cpu.dec_r16(Regs16::BC);
	2
}

// INC B
// =====
// 0x04
fn inc_b(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::B);
	1
}

// DEC B
// =====
// 0x05
fn dec_b(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::B);
	1
}

// INC DE
// ======
// 0x13
fn inc_de(cpu: &mut Cpu) -> u8 {
	cpu.inc_r16(Regs16::DE);
	2
}

// DEC DE
// ======
// 0x1B
fn dec_de(cpu: &mut Cpu) -> u8 {
	cpu.dec_r16(Regs16::DE);
	2
}

// INC D
// =====
// 0x14
fn inc_d(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::D);
	1
}

// DEC D
// =====
// 0x15
fn dec_d(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::D);
	1
}

// INC H
// =====
// 0x24
fn inc_h(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::H);
	1
}

// DEC H
// =====
// 0x25
fn dec_h(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::H);
	1
}

// INC C
// =====
// 0x0C
fn inc_c(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::C);
	1
}

// DEC C
// =====
// 0x0D
fn dec_c(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::C);
	1
}

// INC E
// =====
// 0x1C
fn inc_e(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::E);
	1
}

// DEC E
// =====
// 0x1D
fn dec_e(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::E);
	1
}

// INC L
// =====
// 0x2C
fn inc_l(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::L);
	1
}

// DEC L
// =====
// 0x2D
fn dec_l(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::L);
	1
}

// INC A
// =====
// 0x3C
fn inc_a(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::A);
	1
}

// DEC A
// =====
// 0x3D
fn dec_a(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::A);
	1
}


// DEC SP
// ======
// 0x3B
fn dec_sp(cpu: &mut Cpu) -> u8 {
	cpu.dec_r16(Regs16::SP);
	2
}


// INC SP
// ======
// 0x33
fn inc_sp(cpu: &mut Cpu) -> u8 {
	cpu.inc_r16(Regs16::SP);
	2
}

// INC (HL)
// ======
// 0x34
fn inc_hl8(cpu: &mut Cpu) -> u8 {
	cpu.inc_r8(Regs::HL);
	1
}

// DEC (HL)
// ======
// 0x2B
fn dec_hl8(cpu: &mut Cpu) -> u8 {
	cpu.dec_r8(Regs::HL);
	1
}

// INC HL
// ======
// 0x23
fn inc_hl16(cpu: &mut Cpu) -> u8 {
	cpu.inc_r16(Regs16::HL);
	2
}

// DEC HL
// ======
// 0x2B
fn dec_hl16(cpu: &mut Cpu) -> u8 {
	cpu.dec_r16(Regs16::HL);
	2
}

/*=============================================================*//*=============================================================*/
/*=============================================================*//*=============================================================*/
/*--------------------------- LOAD ----------------------------*//*=============================================================*/
/*=============================================================*//*=============================================================*/
/*=============================================================*//*=============================================================*/



// LD B, C
// ========
// 0x41
fn ld_bc(cpu: &mut Cpu) ->  u8{
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::B, value);
	1
}

// LD B, B
// ========
// 0x40
fn ld_bb(cpu: &mut Cpu) -> u8 {
	1
}

// LD B, D
// ========
// 0x42
fn ld_bd(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::B, value);
	1
}

// LD B, E
// ========
// 0x43
fn ld_be(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::B, value);
	1
}

// LD B, H
// ========
// 0x44
fn ld_bh(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::B, value);
	1
}

// LD B, L
// ========
// 0x45
fn ld_bl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::B, value);
	1
}

// LD B, (HL)
// ============
// 0x46
fn ld_bhl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::B, value);
	2
}

// LD B, A
// ============
// 0x47
fn ld_ba(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::B, value);
	1
}

// LD C, B
// ========
// 0x48
fn ld_cb(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::C, value);
	1
}

// LD C, C
// ========
// 0x49
fn ld_cc(cpu: &mut Cpu) -> u8 {
	1
}


// LD C, D
// ========
// 0x4A
fn ld_cd(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::C, value);
	1
}

// LD C, E
// ========
// 0x4B
fn ld_ce(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::C, value);
	1
}

// LD C, H
// ========
// 0x4C
fn ld_ch(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::C, value);
	1
}

// LD C, L
// ========
// 0x4D
fn ld_cl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::C, value);
	1
}

// LD C, (HL)
// ============
// 0x4E
fn ld_chl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::C, value);
	2
}

// LD C, A
// ============
// 0x4F
fn ld_ca(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::C, value);
	1
}

// LD D, B
// ========
// 0x50
fn ld_db(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::D, value);
	1
}

// LD D, C
// ========
// 0x51
fn ld_dc(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::D, value);
	1
}

// LD D, D
// ========
// 0x52
fn ld_dd(cpu: &mut Cpu) -> u8 {
	1
}

// LD D, E
// ========
// 0x53
fn ld_de(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::D, value);
	1
}

// LD D, H
// ========
// 0x54
fn ld_dh(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::D, value);
	1
}

// LD D, L
// ========
// 0x55
fn ld_dl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::D, value);
	1
}


// LD D, (HL)
// ============
// 0x56
fn ld_dhl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::D, value);
	2
}

// LD D, A
// ============
// 0x57
fn ld_da(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::D, value);
	1
}


// LD E, B
// ========
// 0x58
fn ld_eb(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::E, value);
	1
}

// LD E, C
// ========
// 0x59
fn ld_ec(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::E, value);
	1
}

// LD E, D
// ========
// 0x5A
fn ld_ed(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::E, value);
	1
}

// LD E, E
// ========
// 0x5B
fn ld_ee(cpu: &mut Cpu) -> u8 {
	1
}

// LD E, H
// ========
// 0x5C
fn ld_eh(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::E, value);
	1
}

// LD E, L
// ========
// 0x5D
fn ld_el(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::E, value);
	1
}

// LD E, (HL)
// ============
// 0x5E
fn ld_ehl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::E, value);
	2
}

// LD E, A
// ============
// 0x5F
fn ld_ea(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::E, value);
	1
}

// LD H, B
// ========
// 0x60
fn ld_hb(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::H, value);
	1
}

// LD H, C
// ========
// 0x61
fn ld_hc(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::H, value);
	1
}


// LD H, D
// ========
// 0x62
fn ld_hd(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::H, value);
	1
}

// LD H, E
// ========
// 0x63
fn ld_he(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::H, value);
	1
}

// LD H, H
// ========
// 0x64
fn ld_hh(cpu: &mut Cpu) -> u8 {	
	1
}

// LD H, L
// ========
// 0x65
fn ld_hl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::H, value);
	1
}

// LD H, (HL)
// ============
// 0x66
fn ld_hhl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::H, value);
	2
}

// LD H, A
// ============
// 0x67
fn ld_ha(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::H, value);
	1
}

//	 LD L, B
// ========
// 0x68
fn ld_lb(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::L, value);
	1
}

//	LD L, C
// ========
// 0x69
fn ld_lc(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::L, value);
	1
}

//	LD L, D
// ========
// 0x6A
fn ld_ld(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::L, value);
	1
}

//	LD L, E
// ========
// 0x6B
fn ld_le(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::L, value);
	1
}

//	LD L, H
// ========
// 0x6C
fn ld_lh(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::L, value);
	1
}

//	LD L, L
// ========
// 0x6D
fn ld_ll(cpu: &mut Cpu) -> u8 {
	1
}

//	LD L, (HL)
// ============
// 0x6E
fn ld_lhl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::L, value);
	2
}

//	LD L, A
// ============
// 0x6F
fn ld_la(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::L, value);
	1
}

// LD (HL), B
// ============
// 0x70
fn ld_hlb(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::HL, value);
	2
}

//	LD (HL), C
// ============
// 0x71
fn ld_hlc(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::HL, value);
	2
}

//	LD (HL), D
// ============
// 0x72
fn ld_hld(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::HL, value);
	2
}

//	LD (HL), E
// ============
// 0x73
fn ld_hle(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::HL, value);
	2
}

//	LD (HL), H
// ============
// 0x74
fn ld_hlh(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::HL, value);
	2
}

//	LD (HL), L
// ============
// 0x75
fn ld_hll(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::HL, value);
	2
}

// LD (HL), A
// ============
// 0x77
fn ld_hla(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::HL, value);
	2
}

// LD A, B
// ========
// 0x78
fn ld_ab(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::B);
	cpu.set_r8(Regs::A, value);
	1
}

// LD A, C
// ========
// 0x79
fn ld_ac(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	cpu.set_r8(Regs::A, value);
	1
}

//	LD A, D
// ========
// 0x7A
fn ld_ad(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	cpu.set_r8(Regs::A, value);
	1
}

//	LD A, E
// ========
// 0x7B
fn ld_ae(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	cpu.set_r8(Regs::A, value);
	1
}

//	LD A, H
// ========
// 0x7C
fn ld_ah(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	cpu.set_r8(Regs::A, value);
	1
}

//	LD A, L
// ========
// 0x7D
fn ld_al(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	cpu.set_r8(Regs::A, value);
	1
}

//	LD A, (HL)
// ============
// 0x7E
fn ld_ahl(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::A, value);
	2
}

//	LD A, A
// ============
// 0x7F
fn ld_aa(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::A, value);
	1
}


/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- LD u8 ----------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// LD B, u8
// ========
// 0x06
fn ld_bu8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::B, value);
	2
}

// LD C, u8
// ========
// 0x0E
fn ld_cu8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::C, value);
	2
}

// LD D, u8
// ========
// 0x16
fn ld_du8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::D, value);
	2
}

// LD H, u8
// ========
// 0x26
fn ld_hu8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::H, value);
	2
}


// LD L, u8
// ========
// 0x2E
fn ld_lu8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::L, value);
	2
}

// LD (HL), u8
// ========
// 0x36
fn ld_hlu8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::HL, value);
	3
}

// LD A, u8
// ========
// 0x3E
fn ld_au8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::A, value);
	2
}

// LD E, u8
// ========
// 0x1E
fn ld_eu8(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch();
	cpu.set_r8(Regs::E, value);
	2
}


/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- LD u16 ---------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// LD BC, u16
// ========
// 0x01
fn ld_bcu16(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch_u16();
	cpu.set_r16(Regs16::BC, value);
	3
}

// LD DE, u16
// ========
// 0x11
fn ld_deu16(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch_u16();
	cpu.set_r16(Regs16::DE, value);
	3
}

// LD HL, u16
// ========
// 0x21
fn ld_hlu16(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch_u16();
	cpu.set_r16(Regs16::HL, value);
	3
}

// LD SP, u16
// ========
// 0x31
fn ld_spu16(cpu: &mut Cpu) -> u8 {
	let value = cpu.fetch_u16();
	cpu.set_r16(Regs16::SP, value);
	3
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- LD special -----------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/


// LD (u16), SP
// ========
// 0x08
fn ld_u16sp(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	let sp = cpu.get_r16(Regs16::SP);
	cpu.write_ram(addr, sp.low_bytes());
	cpu.write_ram(addr.wrapping_add(1), sp.high_bytes());
	5
}


// LD A, (BC)
// ========
// 0x0A
fn ld_abc(cpu: &mut Cpu) -> u8 {
	let bc = cpu.get_r16(Regs16::BC);
	let value = cpu.read_ram(bc);
	cpu.set_r8(Regs::A, value);
	2
}

// LD A, (DE)
// ========
// 0x1A
fn ld_ade(cpu: &mut Cpu) -> u8 {
	let de = cpu.get_r16(Regs16::DE);
	let value = cpu.read_ram(de);
	cpu.set_r8(Regs::A, value);
	2
}

// LD A, (HL-)
// ========
// 0x3A
fn ld_ahlm(cpu: &mut Cpu) -> u8 {
	let hl = cpu.get_r16(Regs16::HL);
	let value = cpu.read_ram(hl);
	cpu.set_r8(Regs::A, value);
	cpu.dec_r16(Regs16::HL);
	2
}

// LD A, (HL+)
// ========
// 0x2A
fn ld_ahlp(cpu: &mut Cpu) -> u8 {
	let hl = cpu.get_r16(Regs16::HL);
	let value = cpu.read_ram(hl);
	cpu.set_r8(Regs::A, value);
	cpu.inc_r16(Regs16::HL);
	2
}


// LD (BC), A
// ========
// 0x02
fn ld_bca(cpu: &mut Cpu) -> u8 {
	let bc = cpu.get_r16(Regs16::BC);
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(bc, value);
	2
}

// LD (DE), A
// ========
// 0x12
fn ld_dea(cpu: &mut Cpu) -> u8 {
	let de = cpu.get_r16(Regs16::DE);
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(de, value);
	2
}

// LD (HL+), A
// ========
// 0x22
fn ld_hlpa(cpu: &mut Cpu) -> u8 {
	let hl = cpu.get_r16(Regs16::HL);
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(hl, value);
	cpu.inc_r16(Regs16::HL);
	2
}


// LD (HL-), A
// ========
// 0x32
fn ld_hlma(cpu: &mut Cpu) -> u8 {
	let hl = cpu.get_r16(Regs16::HL);
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(hl, value);
	cpu.dec_r16(Regs16::HL);
	2
}


/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- LD r16 w/ u8 --------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// LD HL, SP + i8
// ========
// 0xF8
fn ld_hlspi8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8 as i16 as u16;
	let sp = cpu.get_r16(Regs16::SP);
	let set_c = check_c_carry_u8(sp.low_bytes(), offset.low_bytes());
	let set_h = check_h_carry_u8(sp.low_bytes(), offset.low_bytes());

	cpu.set_r16(Regs16::HL, offset.wrapping_add(sp));
	cpu.set_flag(Flags::Z, false);
	cpu.set_flag(Flags::N, false);
	cpu.set_flag(Flags::H, set_h);
	cpu.set_flag(Flags::C, set_c);
	3
}

// LD HL, SP - i8
// ========
// 0xF8
fn ld_hlspmi8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8 as i16 as u16;
	let sp = cpu.get_r16(Regs16::SP);
	let set_c = check_c_carry_u8(sp.low_bytes(), offset.low_bytes());
	let set_h = check_h_carry_u8(sp.low_bytes(), offset.low_bytes());

	cpu.set_r16(Regs16::HL, sp.wrapping_sub(offset));
	cpu.set_flag(Flags::Z, false);
	cpu.set_flag(Flags::N, true);
	cpu.set_flag(Flags::H, set_h);
	cpu.set_flag(Flags::C, set_c);
	3
}


// LD (u16), A
// ========
// 0xEA
fn ld_u16a(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(addr, value);
	4
}

// LD A, (u16)
// ========
// 0xFA
fn ld_au16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	let value = cpu.read_ram(addr);
	cpu.set_r8(Regs::A, value);
	4
}

// LD (FF00 + u8), A
// ========
// 0xE0
fn ld_ffu8_a(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch();
	let addr = 0xFF00 + offset as u16;
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(addr, value);
	3
}

// LD A, (FF00 + u8)
// ========
// 0xF0
fn ld_a_ffu8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch();
	let addr = 0xFF00 + offset as u16;
	let value = cpu.read_ram(addr);
	cpu.set_r8(Regs::A, value);
	3
}

// LD (FF00 + C), A
// ========
// 0xE2
fn ld_ffc_a(cpu: &mut Cpu) -> u8 {
	let c = cpu.get_r8(Regs::C);
	let addr = 0xFF00 + c as u16;
	let value = cpu.get_r8(Regs::A);
	cpu.write_ram(addr, value);
	2
}

// LD A, (FF00 + C)
// ========
// 0xF2
fn ld_a_ffc(cpu: &mut Cpu) -> u8 {
	let c = cpu.get_r8(Regs::C);
	let addr = 0xFF00 + c as u16;
	let value = cpu.read_ram(addr);
	cpu.set_r8(Regs::A, value);
	2
}

// LD SP, HL
// ========
// 0xF9
fn ld_sphl(cpu: &mut Cpu) -> u8 {
	let hl = cpu.get_r16(Regs16::HL);
	cpu.set_r16(Regs16::SP, hl);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- ADD A, r8 ------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// ADD A, B
// ========
// 0x80
fn add_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, C
// ========
// 0x81
fn add_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, D
// ========
// 0x82
fn add_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, E
// ========
// 0x83
fn add_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, H
// ========
// 0x84
fn add_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, L
// ========
// 0x85
fn add_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, (HL)
// ========
// 0x86
fn add_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.add_a_u8(val, false);
	2
}

// ADD A, A
// ========
// 0x87
fn add_a(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.add_a_u8(val, false);
	1
}

// ADD A, u8
// ========
// 0xC6
fn add_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.add_a_u8(val, false);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- ADC A, r8 ------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// ADC A, B
// ========
// 0x88
fn adc_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, C
// ========
// 0x89
fn adc_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, D
// ========
// 0x8A
fn adc_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, E
// ========
// 0x8B
fn adc_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, H
// ========
// 0x8C
fn adc_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, L
// ========
// 0x8D
fn adc_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, (HL)
// ========
// 0x8E
fn adc_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.add_a_u8(val, true);
	2
}

// ADC A, A
// ========
// 0x8F
fn adc_aa(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.add_a_u8(val, true);
	1
}

// ADC A, u8
// ========
// 0xCE
fn adc_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.add_a_u8(val, true);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- SUB A, r8 ------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// SUB A, B
// ========
// 0x90
fn sub_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, C
// ========
// 0x91
fn sub_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, D
// ========
// 0x92
fn sub_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, E
// ========
// 0x93
fn sub_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, H
// ========
// 0x94
fn sub_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, L
// ========
// 0x95
fn sub_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, (HL)
// ========
// 0x96
fn sub_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.sub_a_u8(val, false);
	2
}

// SUB A, A
// ========
// 0x97
fn sub_a(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.sub_a_u8(val, false);
	1
}

// SUB A, u8
// ========
// 0xD6
fn sub_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.sub_a_u8(val, false);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- sbc A, r8 ------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// SBC A, B
// ========
// 0x98
fn sbc_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, C
// ========
// 0x99
fn sbc_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, D
// ========
// 0x9A
fn sbc_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, E
// ========
// 0x9B
fn sbc_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, H
// ========
// 0x9C
fn sbc_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, L
// ========
// 0x9D
fn sbc_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, (HL)
// ========
// 0x9E
fn sbc_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.sub_a_u8(val, true);
	2
}

// SBC A, A
// ========
// 0x9F
fn sbc_aa(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.sub_a_u8(val, true);
	1
}

// SBC A, u8
// ========
// 0xDE
fn sbc_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.sub_a_u8(val, true);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- AND A, r8 ------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// AND A, B
// ========
// 0xA0
fn and_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.and_a_u8(val);
	1
}

// AND A, C
// ========
// 0xA1
fn and_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.and_a_u8(val);
	1
}

// AND A, D
// ========
// 0xA2
fn and_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.and_a_u8(val);
	1
}

// AND A, E
// ========
// 0xA3
fn and_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.and_a_u8(val);
	1
}

// AND A, H
// ========
// 0xA4
fn and_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.and_a_u8(val);
	1
}

// AND A, L
// ========
// 0xA5
fn and_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.and_a_u8(val);
	1
}

// AND A, (HL)
// ========
// 0xA6
fn and_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.and_a_u8(val);
	2
}

// AND A, A
// ========
// 0xA7
fn and_a(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.and_a_u8(val);
	1
}

// AND A, u8
// ========
// 0xE6
fn and_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.and_a_u8(val);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- XOR A, r8 ------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// XOR A, B
// ========
// 0xA8
fn xor_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.xor_a_u8(val);
	1
}

// XOR A, C
// ========
// 0xA9
fn xor_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.xor_a_u8(val);
	1
}

// XOR A, D
// ========
// 0xAA
fn xor_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.xor_a_u8(val);
	1
}

// XOR A, E
// ========
// 0xAB
fn xor_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.xor_a_u8(val);
	1
}

// XOR A, H
// ========
// 0xAC
fn xor_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.xor_a_u8(val);
	1
}

// XOR A, L
// ========
// 0xAD
fn xor_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.xor_a_u8(val);
	1
}

// XOR A, (HL)
// ========
// 0xAE
fn xor_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.xor_a_u8(val);
	2
}

// XOR A, A
// ========
// 0xAF
fn xor_aa(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.xor_a_u8(val);
	1
}

// XOR A, u8
// ========
// 0xEE
fn xor_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.xor_a_u8(val);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- OR A, r8 -------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// OR A, B
// ========
// 0xB0
fn or_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.or_a_u8(val);
	1
}

// OR A, C
// ========
// 0xB1
fn or_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.or_a_u8(val);
	1
}

// OR A, D
// ========
// 0xB2
fn or_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.or_a_u8(val);
	1
}

// OR A, E
// ========
// 0xB3
fn or_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.or_a_u8(val);
	1
}

// OR A, H
// ========
// 0xB4
fn or_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.or_a_u8(val);
	1
}

// OR A, L
// ========
// 0xB5
fn or_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.or_a_u8(val);
	1
}

// OR A, (HL)
// ========
// 0xB6
fn or_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.or_a_u8(val);
	2
}

// OR A, A
// ========
// 0xB7
fn or_a(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.or_a_u8(val);
	1
}

// OR A, u8
// ========
// 0xF6
fn or_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.or_a_u8(val);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- CP A, r8 -------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// CP A, B
// ========
// 0xB8
fn cp_ab(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::B);
	cpu.cp_a_u8(val);
	1
}

// CP A, C
// ========
// 0xB9
fn cp_ac(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::C);
	cpu.cp_a_u8(val);
	1
}

// CP A, D
// ========
// 0xBA
fn cp_ad(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::D);
	cpu.cp_a_u8(val);
	1
}

// CP A, E
// ========
// 0xBB
fn cp_ae(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::E);
	cpu.cp_a_u8(val);
	1
}

// CP A, H
// ========
// 0xBC
fn cp_ah(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::H);
	cpu.cp_a_u8(val);
	1
}

// CP A, L
// ========
// 0xBD
fn cp_al(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::L);
	cpu.cp_a_u8(val);
	1
}

// CP A, (HL)
// ========
// 0xBE
fn cp_ahl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::HL);
	cpu.cp_a_u8(val);
	2
}

// CP A, A
// ========
// 0xBF
fn cp_aa(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r8(Regs::A);
	cpu.cp_a_u8(val);
	1
}

// CP A, u8
// ========
// 0xFE
fn cp_au8(cpu: &mut Cpu) -> u8 {
	let val = cpu.fetch();
	cpu.cp_a_u8(val);
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- POP r16 ---------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// POP BC
// ========
// 0xC1
fn pop_bc(cpu: &mut Cpu) -> u8 {
	let val = cpu.pop();
	cpu.set_r16(Regs16::BC, val);
	3
}

// POP DE
// ========
// 0xD1
fn pop_de(cpu: &mut Cpu) -> u8 {
	let val = cpu.pop();
	cpu.set_r16(Regs16::DE, val);
	3
}

// POP HL
// ========
// 0xE1
fn pop_hl(cpu: &mut Cpu) -> u8 {
	let val = cpu.pop();
	cpu.set_r16(Regs16::HL, val);
	3
}

// POP AF
// ========
// 0xF1
fn pop_af(cpu: &mut Cpu) -> u8 {
	let val = cpu.pop();
	cpu.set_r16(Regs16::AF, val);
	3
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- PUSH r16 --------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// PUSH BC
// ========
// 0xC5
fn push_bc(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r16(Regs16::BC);
	cpu.push(val);
	4
}

// PUSH DE
// ========
// 0xD5
fn push_de(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r16(Regs16::DE);
	cpu.push(val);
	4
}

// PUSH HL
// ========
// 0xE5
fn push_hl(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r16(Regs16::HL);
	cpu.push(val);
	4
}

// PUSH AF
// ========
// 0xF5
fn push_af(cpu: &mut Cpu) -> u8 {
	let val = cpu.get_r16(Regs16::AF);
	cpu.push(val);
	4
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- JR i8 ----------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// JR i8
// ========
// 0x18
fn jr_i8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8;
	let addr = cpu.get_pc().wrapping_add_signed(offset as i16);
	cpu.set_pc(addr);
	3
}

// JR NZ, i8
// ========
// 0x20
fn jr_nzi8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8;
	if !cpu.get_flag(Flags::Z) {
		let addr = cpu.get_pc().wrapping_add_signed(offset as i16);
		cpu.set_pc(addr);
		return 3;
	}
	2
}

// JR Z, i8
// ========
// 0x28
fn jr_zi8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8;
	if cpu.get_flag(Flags::Z) {
		let addr = cpu.get_pc().wrapping_add_signed(offset as i16);
		cpu.set_pc(addr);
		return 3;
	}
	2
}

// JR NC, i8
// ========
// 0x30
fn jr_nci8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8;
	if !cpu.get_flag(Flags::C) {
		let addr = cpu.get_pc().wrapping_add_signed(offset as i16);
		cpu.set_pc(addr);
		return 3;
	}
	2
}

// JR C, i8
// ========
// 0x38
fn jr_ci8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8;
	if cpu.get_flag(Flags::C) {
		let addr = cpu.get_pc().wrapping_add_signed(offset as i16);
		cpu.set_pc(addr);
		return 3;
	}
	2
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- JP u16 ---------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// JP u16
// ========
// 0xC3
fn jp_u16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	cpu.set_pc(addr);
	4
}

// JP NZ, u16
// ========
// 0xC2
fn jp_nzu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if !cpu.get_flag(Flags::Z) {
		cpu.set_pc(addr);
		return 4;
	}
	3
}

// JP Z, u16
// ========
// 0xCA
fn jp_zu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if cpu.get_flag(Flags::Z) {
		cpu.set_pc(addr);
		return 4;
	}
	3
}

// JP NC, u16
// ========
// 0xD2
fn jp_ncu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if !cpu.get_flag(Flags::C) {
		cpu.set_pc(addr);
		return 4;
	}
	3
}

// JP C, u16
// ========
// 0xDA
fn jp_cu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if cpu.get_flag(Flags::C) {
		cpu.set_pc(addr);
		return 4;
	}
	3
}

// JP HL
// ========
// 0xE9
fn jp_hl(cpu: &mut Cpu) -> u8 {
	let addr = cpu.get_r16(Regs16::HL);
	cpu.set_pc(addr);
	1
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- CALL u16 -------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// CALL u16
// ========
// 0xCD
fn call_u16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(addr);
	6
}

// CALL NZ, u16
// ========
// 0xC4
fn call_nzu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if !cpu.get_flag(Flags::Z) {
		let ret_addr = cpu.get_pc();
		cpu.push(ret_addr);
		cpu.set_pc(addr);
		return 6;
	}
	3
}

// CALL Z, u16
// ========
// 0xCC
fn call_zu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if cpu.get_flag(Flags::Z) {
		let ret_addr = cpu.get_pc();
		cpu.push(ret_addr);
		cpu.set_pc(addr);
		return 6;
	}
	3
}

// CALL NC, u16
// ========
// 0xD4
fn call_ncu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if !cpu.get_flag(Flags::C) {
		let ret_addr = cpu.get_pc();
		cpu.push(ret_addr);
		cpu.set_pc(addr);
		return 6;
	}
	3
}

// CALL C, u16
// ========
// 0xDC
fn call_cu16(cpu: &mut Cpu) -> u8 {
	let addr = cpu.fetch_u16();
	if cpu.get_flag(Flags::C) {
		let ret_addr = cpu.get_pc();
		cpu.push(ret_addr);
		cpu.set_pc(addr);
		return 6;
	}
	3
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- RET ------------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// RET
// ========
// 0xC9
fn ret(cpu: &mut Cpu) -> u8 {
	let addr = cpu.pop();
	cpu.set_pc(addr);
	4
}

// RET NZ
// ========
// 0xC0
fn ret_nz(cpu: &mut Cpu) -> u8 {
	if !cpu.get_flag(Flags::Z) {
		let addr = cpu.pop();
		cpu.set_pc(addr);
		return 5;
	}
	2
}

// RET Z
// ========
// 0xC8
fn ret_z(cpu: &mut Cpu) -> u8 {
	if cpu.get_flag(Flags::Z) {
		let addr = cpu.pop();
		cpu.set_pc(addr);
		return 5;
	}
	2
}

// RET NC
// ========
// 0xD0
fn ret_nc(cpu: &mut Cpu) -> u8 {
	if !cpu.get_flag(Flags::C) {
		let addr = cpu.pop();
		cpu.set_pc(addr);
		return 5;
	}
	2
}

// RET C
// ========
// 0xD8
fn ret_c(cpu: &mut Cpu) -> u8 {
	if cpu.get_flag(Flags::C) {
		let addr = cpu.pop();
		cpu.set_pc(addr);
		return 5;
	}
	2
}

// RETI
// ========
// 0xD9
// Unlike EI, interrupts are enabled right away, with no one-instruction delay.
fn reti(cpu: &mut Cpu) -> u8 {
	let addr = cpu.pop();
	cpu.set_pc(addr);
	cpu.set_irq(true);
	4
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- RST ------------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// RST 00h
// ========
// 0xC7
fn rst_00h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0000);
	4
}

// RST 08h
// ========
// 0xCF
fn rst_08h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0008);
	4
}

// RST 10h
// ========
// 0xD7
fn rst_10h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0010);
	4
}

// RST 18h
// ========
// 0xDF
fn rst_18h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0018);
	4
}

// RST 20h
// ========
// 0xE7
fn rst_20h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0020);
	4
}

// RST 28h
// ========
// 0xEF
fn rst_28h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0028);
	4
}

// RST 30h
// ========
// 0xF7
fn rst_30h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0030);
	4
}

// RST 38h
// ========
// 0xFF
fn rst_38h(cpu: &mut Cpu) -> u8 {
	let ret_addr = cpu.get_pc();
	cpu.push(ret_addr);
	cpu.set_pc(0x0038);
	4
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- ADD r16 --------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// ADD HL, BC
// ========
// 0x09
fn add_hlbc(cpu: &mut Cpu) -> u8 {
	cpu.add_r16(Regs16::HL, Regs16::BC);
	2
}

// ADD HL, DE
// ========
// 0x19
fn add_hlde(cpu: &mut Cpu) -> u8 {
	cpu.add_r16(Regs16::HL, Regs16::DE);
	2
}

// ADD HL, HL
// ========
// 0x29
fn add_hlhl(cpu: &mut Cpu) -> u8 {
	cpu.add_r16(Regs16::HL, Regs16::HL);
	2
}

// ADD HL, SP
// ========
// 0x39
fn add_hlsp(cpu: &mut Cpu) -> u8 {
	cpu.add_r16(Regs16::HL, Regs16::SP);
	2
}

// ADD SP, i8
// ========
// 0xE8
fn add_spi8(cpu: &mut Cpu) -> u8 {
	let offset = cpu.fetch() as i8 as i16 as u16;
	let sp = cpu.get_r16(Regs16::SP);
	let set_c = check_c_carry_u8(sp.low_bytes(), offset.low_bytes());
	let set_h = check_h_carry_u8(sp.low_bytes(), offset.low_bytes());

	cpu.set_r16(Regs16::SP, sp.wrapping_add(offset));
	cpu.set_flag(Flags::Z, false);
	cpu.set_flag(Flags::N, false);
	cpu.set_flag(Flags::H, set_h);
	cpu.set_flag(Flags::C, set_c);
	4
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- ROTATE A -------------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// RLCA
// ========
// 0x07
// Rotate A left, bit 7 goes to bit 0 and to C. Unlike the CB version, Z is always cleared.
fn rlca(cpu: &mut Cpu) -> u8 {
	cpu.rotate_left(Regs::A, false);
	cpu.set_flag(Flags::Z, false);
	1
}

// RRCA
// ========
// 0x0F
// Rotate A right, bit 0 goes to bit 7 and to C. Unlike the CB version, Z is always cleared.
fn rrca(cpu: &mut Cpu) -> u8 {
	cpu.rotate_right(Regs::A, false);
	cpu.set_flag(Flags::Z, false);
	1
}

// RLA
// ========
// 0x17
// Rotate A left through C. Unlike the CB version, Z is always cleared.
fn rla(cpu: &mut Cpu) -> u8 {
	cpu.rotate_left(Regs::A, true);
	cpu.set_flag(Flags::Z, false);
	1
}

// RRA
// ========
// 0x1F
// Rotate A right through C. Unlike the CB version, Z is always cleared.
fn rra(cpu: &mut Cpu) -> u8 {
	cpu.rotate_right(Regs::A, true);
	cpu.set_flag(Flags::Z, false);
	1
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- CARRY FLAG -----------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// SCF
// ========
// 0x37
// Set Carry Flag. Z is left unchanged.
fn scf(cpu: &mut Cpu) -> u8 {
	cpu.set_flag(Flags::N, false);
	cpu.set_flag(Flags::H, false);
	cpu.set_flag(Flags::C, true);
	1
}

// CCF
// ========
// 0x3F
// Complement Carry Flag: C is flipped. Z is left unchanged.
fn ccf(cpu: &mut Cpu) -> u8 {
	let c = cpu.get_flag(Flags::C);
	cpu.set_flag(Flags::N, false);
	cpu.set_flag(Flags::H, false);
	cpu.set_flag(Flags::C, !c);
	1
}

// CPL
// ========
// 0x2F
// Complement A: every bit of A is flipped. Z and C are left unchanged.
fn cpl(cpu: &mut Cpu) -> u8 {
	let a = cpu.get_r8(Regs::A);
	cpu.set_r8(Regs::A, !a);
	cpu.set_flag(Flags::N, true);
	cpu.set_flag(Flags::H, true);
	1
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- INTERRUPTS -----------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// DI
// ========
// 0xF3
// Disable interrupts.
fn di(cpu: &mut Cpu) -> u8 {
	cpu.set_irq(false);
	1
}

// EI
// ========
// 0xFB
// Enable interrupts.
// TODO: on hardware, interrupts only turn on after the instruction following EI.
fn ei(cpu: &mut Cpu) -> u8 {
	cpu.set_irq(true);
	1
}

/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/*--------------------------- CPU CONTROL ----------------------------*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/
/* ===================================================================*//* ===================================================================*/

// HALT
// ========
// 0x76
// Stop running instructions until an interrupt is requested.
fn halt(cpu: &mut Cpu) -> u8 {
	cpu.set_halted(true);
	1
}

// STOP
// ========
// 0x10
// Two bytes long: the opcode is followed by one unused byte, skipped here.
// TODO: on hardware, STOP sleeps until a button is pressed, and resets the DIV timer.
fn stop(cpu: &mut Cpu) -> u8 {
	cpu.fetch();
	cpu.set_halted(true);
	1
}

// DAA
// ========
// 0x27
// Adjust A back to BCD (two decimal digits) after an addition or subtraction.
fn daa(cpu: &mut Cpu) -> u8 {
	let mut a = cpu.get_r8(Regs::A) as i32;

	if cpu.get_flag(Flags::N) {
		if cpu.get_flag(Flags::H) {
			a = (a - 6) & 0xFF;
		}
		if cpu.get_flag(Flags::C) {
			a -= 0x60;
		}
	} else {
		if cpu.get_flag(Flags::H) || (a & 0x0F) > 0x09 {
			a += 0x06;
		}
		if cpu.get_flag(Flags::C) || a > 0x9F {
			a += 0x60;
		}
	}
	
	if (a & 0x100) == 0x100 {
		cpu.set_flag(Flags::C, true);
	}
	a &= 0xFF;
	cpu.set_r8(Regs::A, a as u8);
	cpu.set_flag(Flags::Z, a == 0);
	cpu.set_flag(Flags::H, false);
	1
}