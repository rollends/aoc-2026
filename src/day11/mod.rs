/*
Copyright 2026 Rollen S. D'Souza

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this
   list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice,
   this list of conditions and the following disclaimer in the documentation
   and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors
   may be used to endorse or promote products derived from this software without
   specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS “AS IS” AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/
mod tests;

use std::collections::HashSet;

use regex::Regex;


#[derive(PartialEq, Eq, Clone, Debug, PartialOrd, Ord, Hash)]
pub struct Accumulator {
    acc: isize,
}

impl std::fmt::Display for Accumulator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "(Accumulator {{{}}})", self.acc)
    }
}

pub trait Instruction {
    fn execute(self: &Self, state: Accumulator) -> Accumulator;
    fn coexecute(self: &Self, costates: Vec<Accumulator>) -> Vec<Accumulator>;
}

struct Program {
    instructions: Vec<Box<dyn Instruction>>,
}

// struct Register {}

struct Constant {
    value: isize,
}

struct Add {
    // out: Register,
    // in_register: Register,
    in_offset: Constant,
}

struct Subtract {
    // out: Register,
    // in_register: Register,
    in_offset: Constant,
}

pub enum ConditionOperator {
    LessThan,
    GreaterThan,
}

struct Conditional {
    instruction: Box<dyn Instruction>,
    // in_register: Register,
    operator: ConditionOperator,
    in_operand: Constant,
}

impl Instruction for Add {
    fn execute(&self, state: Accumulator) -> Accumulator {
        Accumulator {
            acc: (state.acc + self.in_offset.value),
        }
    }

    fn coexecute(self: &Self, costates: Vec<Accumulator>) -> Vec<Accumulator> {
        let coinstruction = add(-self.in_offset.value);
        costates.into_iter().map(|s| coinstruction.execute(s)).collect()
    }
}

impl Instruction for Subtract {
    fn execute(&self, state: Accumulator) -> Accumulator {
        Accumulator {
            acc: (self.in_offset.value - state.acc),
        }
    }

    fn coexecute(self: &Self, costates: Vec<Accumulator>) -> Vec<Accumulator> {
        let coinstruction = self;
        costates.into_iter().map(|s| coinstruction.execute(s)).collect()
    }
}

impl Instruction for Program {
    fn execute(&self, state: Accumulator) -> Accumulator {
        let mut current_state: Accumulator = state;
        for instruction in self.instructions.iter() {
            current_state = instruction.execute(current_state)
        }
        current_state
    }

    fn coexecute(self: &Self, costates: Vec<Accumulator>) -> Vec<Accumulator> {
        let mut current_costates = costates;
        for coinstruction in self.instructions.iter().rev() {
            current_costates = coinstruction.coexecute(current_costates)
        }
        current_costates
    }
}

impl Instruction for Conditional {
    fn execute(&self, state: Accumulator) -> Accumulator {
        let condition_result = match self.operator {
            ConditionOperator::LessThan => state.acc < self.in_operand.value,
            ConditionOperator::GreaterThan => state.acc > self.in_operand.value,
        };

        if condition_result {
            self.instruction.execute(state)
        } else {
            state
        }
    }

    fn coexecute(self: &Self, costates: Vec<Accumulator>) -> Vec<Accumulator> {
        // Prevent duplicates.
        let mut new_costates_set : HashSet<Accumulator> = HashSet::new();

        for cs in costates.into_iter() {
            // Two cases. Either the instruction executed or it didn't.
            let candidate_costates = std::iter::chain(self.instruction.coexecute(vec![cs.clone()]).into_iter(), [cs.clone()].into_iter());

            new_costates_set.extend(candidate_costates.into_iter().filter(|s| self.execute(s.clone()) == cs.clone()));
        }

        new_costates_set.into_iter().collect()
    }
}

pub fn add(value: isize) -> Box<dyn Instruction> {
    Box::new(Add {
        // out: Register {},
        // in_register: Register {},
        in_offset: Constant { value: value },
    })
}

pub fn subtract(value: isize) -> Box<dyn Instruction> {
    Box::new(Subtract {
        // out: Register {},
        // in_register: Register {},
        in_offset: Constant { value: value },
    })
}

pub fn conditioned(
    instruction: Box<dyn Instruction>,
    operator: ConditionOperator,
    in_operand: isize,
) -> Box<dyn Instruction> {
    Box::new(Conditional {
        instruction: instruction,
        // in_register: Register {},
        operator: operator,
        in_operand: Constant { value: in_operand },
    })
}

pub fn program(instructions: Vec<Box<dyn Instruction>>) -> Box<dyn Instruction> {
    Box::new(Program {
        instructions: instructions,
    })
}

pub fn make_accumulator(item_number : isize) -> Accumulator {
    Accumulator { acc: item_number }
}

impl std::str::FromStr for Box<dyn Instruction> {
    type Err = String;    


    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let re_add = Regex::new(r"acc\s*=\s*acc\s+\+\s+(?<offset>(-?)\d+)").unwrap();
        let re_sub = Regex::new(r"acc\s*=\s*(?<offset>(-?)\d+)\s*-\s*acc").unwrap();
        let re_cond = Regex::new(r"if acc\s*(?<operator>[><])\s*(?<number>(-?)\d+)").unwrap();

        let mut instructions = Vec::new();
        for line in s.split_terminator('\n') {
            let mut temp_instruction : Option<Box<dyn Instruction>> = None;

            if let Some(caps) = re_add.captures(line) {
                // Its an add command!
                let offset_number = caps.name("offset").unwrap().as_str().parse().unwrap();
                temp_instruction = Some(add(offset_number));
            } else if let Some(caps) = re_sub.captures(line) {
                // Its a subtract command!
                let offset_number = caps.name("offset").unwrap().as_str().parse().unwrap();
                temp_instruction = Some(subtract(offset_number));
            }

            if let Some(instruction) = temp_instruction {
                let mut final_instruction = instruction;

                if let Some(caps) = re_cond.captures(line) {
                    // Its a conditional command.
                    let operator = 
                        match caps.name("operator").unwrap().as_str() {
                            "<" => ConditionOperator::LessThan,
                            ">" => ConditionOperator::GreaterThan,
                            _ => todo!(),
                        };
                    let comp_number = caps.name("number").unwrap().as_str().parse().unwrap();
                    final_instruction = conditioned(final_instruction, operator, comp_number);
                }

                instructions.push(final_instruction)
            }
        }

        Ok(program(instructions))
    }
}
