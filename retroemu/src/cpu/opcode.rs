use std::arch::x86_64::_SIDD_MASKED_NEGATIVE_POLARITY;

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
	ret_nc,		pop_de,		jp_ncu16,	_,			call_ncu16,	push_de,	sub_au8,	rst_10h,	ret_c,		reti,		jp_cu16,	_,			call_cu16,	_,			sbc_au8,	rst_18h,	// 0xD0
	ld_ffu8_a,	pop_hl,		ld_ffc_a,	_,			_,			push_hl,	and_au8,	rst_20h,	add_spi8,	jp_hl,		ld_u16a,	_,			_,			_,			xor_au8,	rst_28h,	// 0xE0
	ld_a_ffu8,	pop_af,		ld_a_ffc,	di,			_,			push_af,	or_au8,		rst_30h,	ld_hlspi8,	ld_sphl,	ld_au16,	ei,			_,			_,			cp_au8,		rst_38h,	// 0xF0
];


pub fn execute(cpu: &mut Cpu) -> u8 {
	let op_index = cpu.fetch();
	
	OPCODES[op_index as usize](cpu)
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
	1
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
	1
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
	1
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
	1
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
	1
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
	1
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
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
}

//	LD (HL), C
// ============
// 0x71
fn ld_hlc(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::C);
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
}

//	LD (HL), D
// ============
// 0x72
fn ld_hld(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::D);
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
}

//	LD (HL), E
// ============
// 0x73
fn ld_hle(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::E);
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
}

//	LD (HL), H
// ============
// 0x74
fn ld_hlh(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::H);
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
}

//	LD (HL), L
// ============
// 0x75
fn ld_hll(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::L);
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
}

// LD (HL), A
// ============
// 0x77
fn ld_hla(cpu: &mut Cpu) -> u8 {
	let value = cpu.get_r8(Regs::A);
	let hl = cpu.get_r8(Regs::HL);
	cpu.set_r8(Regs::HL, value);
	1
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
	1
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
	2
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
	cpu.write_ram(addr + 1, sp.high_bytes());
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