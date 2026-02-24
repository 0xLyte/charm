//! Main instruction objects.

use super::config::*;
use super::consts::*;
use super::formatter::*;
use super::operand::*;
use crate::error::*;

/// Type that identifies the possible encoding of an instruction.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Encoding {
    None,
    Alt1,
    Alt2,
    Alt3,
    Alt4,
    Alt5,
}

/// Type that represents an instruction.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub struct Instruction {
    ////TODO: change visibility
    pub code: Code,
    pub encoding: Encoding,
    pub mnemonic: Mnemonic,
    pub pc: u32,
    pub size: usize,
    pub operands: [Operand; MAX_OPERAND_COUNT],
}

impl Instruction {
    /// Instruction builder.
    pub fn builder(code: Code) -> InstructionBuilder {
        let mut instruction = Instruction::default();
        instruction.code = code;
        instruction.encoding = Encoding::None;
        instruction.mnemonic = code.mnemonic(&instruction);
        instruction.pc = 0;
        instruction.size = code.size(&instruction);
        InstructionBuilder { inner: instruction }
    }

    /// Creates an instruction with no operands.
    pub fn with_0(code: Code) -> Instruction {
        Instruction::builder(code).build()
    }

    /// Creates an instruction with one operand.
    pub fn with_1(code: Code, op0: impl Into<Operand>) -> Result<Instruction> {
        Ok(Instruction::builder(code).op0(op0)?.build())
    }

    /// Creates an instruction with two operands.
    pub fn with_2(
        code: Code,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder(code).op0(op0)?.op1(op1)?.build())
    }

    /// Creates an instruction with three operands.
    pub fn with_3(
        code: Code,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder(code)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .build())
    }

    /// Creates an instruction with four operands.
    pub fn with_4(
        code: Code,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder(code)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .build())
    }

    /// Creates an instruction with five operands.
    pub fn with_5(
        code: Code,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
        op4: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder(code)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .op4(op4)?
            .build())
    }

    /// Creates an instruction with six operands.
    pub fn with_6(
        code: Code,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
        op4: impl Into<Operand>,
        op5: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder(code)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .op4(op4)?
            .op5(op5)?
            .build())
    }

    /// Creates an instruction with seven operands.
    pub fn with_7(
        code: Code,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
        op4: impl Into<Operand>,
        op5: impl Into<Operand>,
        op6: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder(code)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .op4(op4)?
            .op5(op5)?
            .op6(op6)?
            .build())
    }

    /// Creates an instruction with a given encoding and with no operands.
    pub fn with_encoding_0(code: Code, encoding: Encoding) -> Instruction {
        Instruction::builder_multi(code, encoding).build()
    }

    /// Creates an instruction with a given encoding and with no operands.
    pub fn with_encoding_1(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding).op0(op0)?.build())
    }

    /// Creates an instruction with a given encoding and with two operands.
    pub fn with_encoding_2(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding)
            .op0(op0)?
            .op1(op1)?
            .build())
    }

    /// Creates an instruction with a given encoding and with three operands.
    pub fn with_encoding_3(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .build())
    }

    /// Creates an instruction with a given encoding and with four operands.
    pub fn with_encoding_4(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .build())
    }

    /// Creates an instruction with a given encoding and with five operands.
    pub fn with_encoding_5(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
        op4: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .op4(op4)?
            .build())
    }

    /// Creates an instruction with a given encoding and with six operands.
    pub fn with_encoding_6(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
        op4: impl Into<Operand>,
        op5: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .op4(op4)?
            .op5(op5)?
            .build())
    }

    /// Creates an instruction with a given encoding and with seven operands.
    pub fn with_encoding_7(
        code: Code,
        encoding: Encoding,
        op0: impl Into<Operand>,
        op1: impl Into<Operand>,
        op2: impl Into<Operand>,
        op3: impl Into<Operand>,
        op4: impl Into<Operand>,
        op5: impl Into<Operand>,
        op6: impl Into<Operand>,
    ) -> Result<Instruction> {
        Ok(Instruction::builder_multi(code, encoding)
            .op0(op0)?
            .op1(op1)?
            .op2(op2)?
            .op3(op3)?
            .op4(op4)?
            .op5(op5)?
            .op6(op6)?
            .build())
    }

    /// Builder for an instruction with multiple encodings.
    pub fn builder_multi(code: Code, encoding: Encoding) -> InstructionBuilder {
        let mut instruction = Instruction::default();
        instruction.code = code;
        instruction.encoding = encoding;
        instruction.mnemonic = code.mnemonic(&instruction);
        instruction.pc = 0;
        instruction.size = code.size(&instruction);
        InstructionBuilder { inner: instruction }
    }

    /// Returns the operand at `index`.
    pub fn get_op(&self, index: usize) -> &Operand {
        if index >= MAX_OPERAND_COUNT {
            todo!()
        }
        &self.operands[index]
    }

    /// Sets the operand at `index`.
    pub fn set_op(&mut self, index: usize, operand: impl Into<Operand>) -> Result<()> {
        if index >= MAX_OPERAND_COUNT {
            return Err(OperandError::OperandIndexOutOfRange(
                index,
                MAX_OPERAND_COUNT,
            ))?;
        }
        let operand = operand.into();
        self.code.check_op(index, &self, &operand)?;
        self.operands[index] = operand;
        Ok(())
    }

    /// Returns operand #0.
    pub fn op0(&self) -> &Operand {
        &self.operands[0]
    }

    /// Returns operand #1.
    pub fn op1(&self) -> &Operand {
        &self.operands[1]
    }

    /// Returns operand #2.
    pub fn op2(&self) -> &Operand {
        &self.operands[2]
    }

    /// Returns operand #3.
    pub fn op3(&self) -> &Operand {
        &self.operands[3]
    }

    /// Returns operand #4.
    pub fn op4(&self) -> &Operand {
        &self.operands[4]
    }

    /// Returns operand #5.
    pub fn op5(&self) -> &Operand {
        &self.operands[5]
    }

    /// Returns operand #6.
    pub fn op6(&self) -> &Operand {
        &self.operands[6]
    }

    /// Formats the instruction.
    pub fn format(
        &self,
        fmt: &mut impl Formatter,
        output: &mut impl FormatterOutput,
        config: &Config,
    ) -> Result<()> {
        self.code.format(self, fmt, output, config)
    }

    /// Returns the instruction condition type.
    pub fn condition(&self) -> ConditionalInstruction {
        self.code.condition(self)
    }
}

impl Default for Instruction {
    fn default() -> Self {
        Self {
            code: Code::Invalid,
            mnemonic: Mnemonic::Invalid,
            encoding: Encoding::None,
            operands: [Operand::default(); MAX_OPERAND_COUNT],
            pc: 0,
            size: 0,
        }
    }
}

/// Type that represents an instruction builder.
pub struct InstructionBuilder {
    inner: Instruction,
}

impl InstructionBuilder {
    /// Sets the operand at `index`.
    pub fn operand(mut self, index: usize, operand: impl Into<Operand>) -> Result<Self> {
        if index >= MAX_OPERAND_COUNT {
            return Err(OperandError::OperandIndexOutOfRange(
                index,
                MAX_OPERAND_COUNT,
            ))?;
        }
        let operand = operand.into();
        self.inner.code.check_op(index, &self.inner, &operand)?;
        self.inner.operands[index] = operand;
        Ok(self)
    }

    /// Sets operand #0.
    pub fn op0(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(0, operand)
    }

    /// Sets operand #1.
    pub fn op1(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(1, operand)
    }

    /// Sets operand #2.
    pub fn op2(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(2, operand)
    }

    /// Sets operand #3.
    pub fn op3(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(3, operand)
    }

    /// Sets operand #4.
    pub fn op4(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(4, operand)
    }

    /// Sets operand #5.
    pub fn op5(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(5, operand)
    }

    /// Sets operand #6.
    pub fn op6(self, operand: impl Into<Operand>) -> Result<Self> {
        self.operand(6, operand)
    }

    /// Consumes the builder and creates the instruction.
    pub fn build(self) -> Instruction {
        self.inner
    }
}

/// Type that represents the state of an IT block.
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub struct ItBlock {
    pub(crate) condition: Condition,
    pub(crate) states: [ItCondition; 4],
    pub(crate) index: usize,
    pub(crate) count: usize,
}

/// Type that represents an element of an [`InstructionBlock`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub enum InstructionBlockElement {
    Instruction(Instruction),
    Label(u64),
}

impl From<Instruction> for InstructionBlockElement {
    fn from(value: Instruction) -> Self {
        InstructionBlockElement::Instruction(value)
    }
}

impl From<u64> for InstructionBlockElement {
    fn from(value: u64) -> Self {
        InstructionBlockElement::Label(value)
    }
}

/// Type that represents an instruction block, which is a list of consecutive instructions starting
/// from a given address.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash, Default)]
pub struct InstructionBlock {
    pub pc: u32,
    pub instructions: Vec<InstructionBlockElement>,
}

impl InstructionBlock {
    /// Creates a new instruction block starting at `pc`.
    pub fn new(pc: u32) -> Self {
        Self {
            pc,
            instructions: vec![],
        }
    }

    /// Creates an instruction block at address `pc` from a vector of instructions.
    pub fn with_instructions(pc: u32, instructions: Vec<InstructionBlockElement>) -> Self {
        Self { pc, instructions }
    }

    /// Adds an instruction to the end of the block.
    pub fn push_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction.into())
    }

    /// Adds a label to the end of the block.
    pub fn push_label(&mut self, label: u64) {
        self.instructions.push(label.into())
    }
}
