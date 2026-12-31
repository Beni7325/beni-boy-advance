use crate::cpu::registers::Cpsr;

#[derive(Clone, Copy)]
pub enum Cond {
    Eq,
    Ne,
    Cs,
    Cc,
    Mi,
    Pl,
    Vs,
    Vc,
    Hi,
    Ls,
    Ge,
    Lt,
    Gt,
    Le,
    Al,
    Nv
}

impl From<u32> for Cond {
    fn from(cond: u32) -> Self {
        match cond {
             0 => Cond::Eq,  1 => Cond::Ne,  2 => Cond::Cs,  3 => Cond::Cc,
             4 => Cond::Mi,  5 => Cond::Pl,  6 => Cond::Vs,  7 => Cond::Vc,
             8 => Cond::Hi,  9 => Cond::Ls, 10 => Cond::Ge, 11 => Cond::Lt,
            12 => Cond::Gt, 13 => Cond::Le, 14 => Cond::Al, 15 => Cond::Nv,
            _ => unreachable!(),
        }
    }
}

impl Cond {
    pub fn passes(self, cpsr: &Cpsr) -> bool {
        match self {
            Cond::Eq =>  cpsr.z,
            Cond::Ne => !cpsr.z,
            Cond::Cs =>  cpsr.c,
            Cond::Cc => !cpsr.c,
            Cond::Mi =>  cpsr.n,
            Cond::Pl => !cpsr.n,
            Cond::Vs =>  cpsr.v,
            Cond::Vc => !cpsr.v,
            Cond::Hi =>  cpsr.c && !cpsr.z,
            Cond::Ls => !cpsr.c ||  cpsr.z,
            Cond::Ge =>  cpsr.n == cpsr.v,
            Cond::Lt =>  cpsr.n != cpsr.v,
            Cond::Gt => !cpsr.z && (cpsr.n == cpsr.v),
            Cond::Le =>  cpsr.z || (cpsr.n != cpsr.v),
            Cond::Al => true,
            Cond::Nv => false,
        }
    }
}
