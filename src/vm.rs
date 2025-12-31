use std::usize;

use super::instruction::Opcode;
pub struct VM {
    registers: [i32; 32],
    pc: usize,
    program: Vec<u8>, //vector of bytes
    remainder: u32,
    equal_flag: bool, //flag to check if two values are equal
    heap: Vec<i32>, //heap memory storage
    heap_ptr: usize, //next free heap address
}

impl VM {
    pub fn new() -> VM {
        VM {
            registers: [0; 32],
            program: vec![],
            pc: 0,
            remainder: 0,
            equal_flag: false,
            heap: vec![],
            heap_ptr: 0,
        }
    }
    fn decode_opcode(&mut self) -> Opcode {
        let opcode = Opcode::from(self.program[self.pc]);
        self.pc += 1;
        opcode
    }
    fn next8bits(&mut self) -> u8 {
        let result = self.program[self.pc];
        self.pc += 1;
        result
    }

    fn next16bits(&mut self) -> u16 {
        let result = ((self.program[self.pc] as u16) << 8) | self.program[self.pc + 1] as u16;
        self.pc += 2;
        result
    }

    fn execute_instruction(&mut self) -> bool {
        if self.pc >= self.program.len() {
            return false;
        }
        match self.decode_opcode() {
            Opcode::HLT => {
                println!("HLT Encountered");
                return false;
            }
            Opcode::LOAD => {
                let register = self.next8bits() as usize;
                let number = self.next16bits() as u16;
                self.registers[register] = number as i32;
                // continue;
            }
            Opcode::ADD => {
                let register1 = self.next8bits() as usize;
                let register2 = self.next8bits() as usize;
                let result_register = self.next8bits() as usize;
                self.registers[result_register] =
                    self.registers[register1] + self.registers[register2];
            }
            Opcode::SUB => {
                let register1 = self.next8bits() as usize;
                let register2 = self.next8bits() as usize;
                let result_register = self.next8bits() as usize;
                self.registers[result_register] =
                    self.registers[register1] - self.registers[register2];
            }
            Opcode::MUL => {
                let register1 = self.next8bits() as usize;
                let register2 = self.next8bits() as usize;
                let result_register = self.next8bits() as usize;
                self.registers[result_register] =
                    self.registers[register1] * self.registers[register2];
            }
            Opcode::DIV => {
                let register1 = self.next8bits() as usize;
                let register2 = self.next8bits() as usize;
                let result_register = self.next8bits() as usize;
                if self.registers[register2] == 0 {
                    println!("Error: Division by zero");
                    return false;
                }
                self.registers[result_register] =
                    self.registers[register1] / self.registers[register2];
                self.remainder = (self.registers[register1] % self.registers[register2]) as u32;
            }
            Opcode::JMP => {
                let target = self.registers[self.next8bits() as usize];
                self.pc = target as usize;
            }
            Opcode::JMPF => {
                let value = self.registers[self.next8bits() as usize];
                self.pc += value as usize;
            }
            Opcode::JMPB => {
                let value = self.registers[self.next8bits() as usize];
                self.pc -= value as usize;
            }
            Opcode::EQ => {
                let v1 = self.registers[self.next8bits() as usize];
                let v2 = self.registers[self.next8bits() as usize];
                self.equal_flag = v1 == v2;
                self.next8bits();
            }
            Opcode::NEQ => {
                let v1 = self.registers[self.next8bits() as usize];
                let v2 = self.registers[self.next8bits() as usize];
                self.equal_flag = v1 != v2;
                self.next8bits();
            }
            Opcode::GT => {
                let v1 = self.registers[self.next8bits() as usize];
                let v2 = self.registers[self.next8bits() as usize];
                self.equal_flag = v1 > v2;
                self.next8bits();
            }
            Opcode::LT => {
                let v1 = self.registers[self.next8bits() as usize];
                let v2 = self.registers[self.next8bits() as usize];
                self.equal_flag = v1 < v2;
                self.next8bits();
            }
            Opcode::GTE => {
                let v1 = self.registers[self.next8bits() as usize];
                let v2 = self.registers[self.next8bits() as usize];
                self.equal_flag = v1 >= v2;
                self.next8bits();
            }
            Opcode::LTE => {
                let v1 = self.registers[self.next8bits() as usize];
                let v2 = self.registers[self.next8bits() as usize];
                self.equal_flag = v1 <= v2;
                self.next8bits();
            }
            Opcode::ALLOC => {
                let size_reg = self.next8bits() as usize;
                let result_reg = self.next8bits() as usize;
                let size = self.registers[size_reg] as usize;

                // Store the current heap pointer (allocation address)
                let addr = self.heap_ptr;

                // Allocate space on the heap
                for _ in 0..size {
                    self.heap.push(0);
                }

                // Update heap pointer
                self.heap_ptr += size;

                // Return the allocation address in the result register
                self.registers[result_reg] = addr as i32;

                self.next8bits(); // padding
            }
            Opcode::STORE => {
                let addr_reg = self.next8bits() as usize;
                let value_reg = self.next8bits() as usize;
                let addr = self.registers[addr_reg] as usize;
                let value = self.registers[value_reg];

                // Bounds check
                if addr >= self.heap.len() {
                    println!("Error: Heap access out of bounds");
                    return false;
                }

                self.heap[addr] = value;
                self.next8bits(); // padding
            }
            Opcode::LOADMEM => {
                let addr_reg = self.next8bits() as usize;
                let dest_reg = self.next8bits() as usize;
                let addr = self.registers[addr_reg] as usize;

                // Bounds check
                if addr >= self.heap.len() {
                    println!("Error: Heap access out of bounds");
                    return false;
                }

                self.registers[dest_reg] = self.heap[addr];
                self.next8bits(); // padding
            }

            _ => {
                println!("unrecognized opcode, terminating");

                return false;
            }
        }
        true
    }
    pub fn run_once(&mut self) -> bool {
        self.execute_instruction()
    }

    pub fn run(&mut self) {
        loop {
            if !self.execute_instruction() {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    pub fn get_test_vm() -> VM {
        let mut test_vm = VM::new();
        test_vm.registers[0] = 5;
        test_vm.registers[1] = 10;
        // test_vm.float_registers[0] = 5.0;
        // test_vm.float_registers[1] = 10.0;
        test_vm
    }
    #[test]
    fn test_create_vm() {
        let test_vm = VM::new();
        assert_eq!(test_vm.registers[0], 0)
    }

    #[test]
    fn test_opcode_hlt() {
        let mut test_vm = VM::new();
        let test_bytes = vec![0, 0, 0, 0];
        test_vm.program = test_bytes;
        test_vm.run_once();
        assert_eq!(test_vm.pc, 1);
    }

    #[test]
    fn test_opcode_igl() {
        let mut test_vm = VM::new();
        let test_bytes = vec![0, 200, 0, 0];
        test_vm.program = test_bytes;
        test_vm.run_once();
        assert_eq!(test_vm.pc, 1);
    }

    #[test]
    fn test_opcode_load() {
        let mut test_vm = VM::new();
        let test_bytes = vec![1, 0, 1, 244];
        test_vm.program = test_bytes;
        test_vm.run_once();
        assert_eq!(test_vm.registers[0], 500);
    }
    #[test]
    fn test_add_opcode() {
        let mut test_vm = VM::new();
        test_vm.registers[0] = 10;
        test_vm.registers[1] = 20;
        test_vm.program = vec![2, 0, 1, 2, 0];
        test_vm.run_once();
        assert_eq!(test_vm.registers[2], 30);
    }

    #[test]
    fn test_sub_opcode() {
        let mut test_vm = VM::new();
        test_vm.registers[0] = 20;
        test_vm.registers[1] = 10;
        test_vm.program = vec![3, 0, 1, 2, 0];
        test_vm.run_once();
        assert_eq!(test_vm.registers[2], 10);
    }

    #[test]
    fn test_mul_opcode() {
        let mut test_vm = VM::new();
        test_vm.registers[0] = 10;
        test_vm.registers[1] = 20;
        test_vm.program = vec![4, 0, 1, 2, 0];
        test_vm.run_once();
        assert_eq!(test_vm.registers[2], 200);
    }

    #[test]
    fn test_div_opcode() {
        let mut test_vm = VM::new();
        test_vm.registers[0] = 20;
        test_vm.registers[1] = 10;
        test_vm.program = vec![5, 0, 1, 2, 0];
        test_vm.run_once();
        assert_eq!(test_vm.registers[2], 2);
    }

    #[test]
    fn test_div_opcode_remainder() {
        let mut test_vm = VM::new();
        test_vm.registers[0] = 20;
        test_vm.registers[1] = 3;
        test_vm.program = vec![5, 0, 1, 2, 0];
        test_vm.run_once();
        assert_eq!(test_vm.remainder, 2);
    }

    #[test]
    fn test_jmp_opcode() {
        let mut test_vm = get_test_vm();
        test_vm.registers[0] = 1;
        test_vm.program = vec![6, 0, 0, 0];
        test_vm.run_once();
        assert_eq!(test_vm.pc, 1);
    }

    #[test]
    fn test_jmpf_opcode() {
        let mut test_vm = get_test_vm();
        test_vm.registers[0] = 2;
        test_vm.program = vec![7, 0, 0, 0, 6, 0, 0, 0];
        test_vm.run_once();
        assert_eq!(test_vm.pc, 4);
    }

    #[test]
    fn test_jmpb_opcode() {
        let mut test_vm = get_test_vm();
        test_vm.registers[0] = 1;
        test_vm.program = vec![8, 0, 0, 0];
        test_vm.run_once();
        assert_eq!(test_vm.pc, 1);
    }

    #[test]
    fn test_eq_opcode() {
        let mut test_vm = get_test_vm();
        test_vm.registers[0] = 10;
        test_vm.registers[1] = 10;
        test_vm.program = vec![9, 0, 1, 0]; // EQ Opcode followed by its operands
        test_vm.run_once();
        assert_eq!(test_vm.equal_flag, true);

        // Reset PC and change the value of register 1 for the next test
        test_vm.pc = 0;
        test_vm.registers[1] = 20;
        test_vm.program = vec![9, 0, 1, 0]; // Reset the program for the next EQ test
        test_vm.run_once();
        assert_eq!(test_vm.equal_flag, false);
    }

    #[test]
    fn test_alloc_opcode() {
        let mut test_vm = VM::new();
        // ALLOC 5 words, store address in register 0
        test_vm.registers[1] = 5; // Size to allocate
        test_vm.program = vec![16, 1, 0, 0]; // ALLOC size_reg=1, result_reg=0
        test_vm.run_once();

        // Address should be 0 (first allocation)
        assert_eq!(test_vm.registers[0], 0);
        // Heap should have 5 elements
        assert_eq!(test_vm.heap.len(), 5);
        // Heap pointer should be at 5
        assert_eq!(test_vm.heap_ptr, 5);
    }

    #[test]
    fn test_alloc_multiple() {
        let mut test_vm = VM::new();
        // First allocation: 3 words
        test_vm.registers[1] = 3;
        test_vm.program = vec![16, 1, 0, 0]; // ALLOC size_reg=1, result_reg=0
        test_vm.run_once();
        assert_eq!(test_vm.registers[0], 0); // First address at 0

        // Second allocation: 2 words
        test_vm.pc = 0;
        test_vm.registers[1] = 2;
        test_vm.run_once();
        assert_eq!(test_vm.registers[0], 3); // Second address at 3 (after first allocation)
        assert_eq!(test_vm.heap.len(), 5); // Total 5 words allocated
        assert_eq!(test_vm.heap_ptr, 5);
    }

    #[test]
    fn test_store_opcode() {
        let mut test_vm = VM::new();
        // Allocate 5 words
        test_vm.registers[1] = 5;
        test_vm.program = vec![16, 1, 2, 0]; // ALLOC to reg 2
        test_vm.run_once();

        // Store value 42 at address 0
        test_vm.pc = 0;
        test_vm.registers[0] = 0; // Address
        test_vm.registers[1] = 42; // Value to store
        test_vm.program = vec![17, 0, 1, 0]; // STORE addr_reg=0, value_reg=1
        test_vm.run_once();

        assert_eq!(test_vm.heap[0], 42);
    }

    #[test]
    fn test_load_mem_opcode() {
        let mut test_vm = VM::new();
        // Allocate 5 words
        test_vm.registers[1] = 5;
        test_vm.program = vec![16, 1, 2, 0]; // ALLOC to reg 2
        test_vm.run_once();

        // Store value 99 at address 2
        test_vm.heap[2] = 99;

        // Load from address 2 into register 3
        test_vm.pc = 0;
        test_vm.registers[0] = 2; // Address
        test_vm.program = vec![18, 0, 3, 0]; // LOADMEM addr_reg=0, dest_reg=3
        test_vm.run_once();

        assert_eq!(test_vm.registers[3], 99);
    }

    #[test]
    fn test_heap_integration() {
        let mut test_vm = VM::new();

        // Complete workflow:
        // 1. Load size into register
        // 2. Allocate memory
        // 3. Store values
        // 4. Load values back

        test_vm.program = vec![
            // LOAD 10 into register 0 (size)
            1, 0, 0, 10,
            // ALLOC using register 0, store address in register 1
            16, 0, 1, 0,
            // LOAD 42 into register 2 (value to store)
            1, 2, 0, 42,
            // LOAD 0 into register 3 (offset)
            1, 3, 0, 0,
            // ADD register 1 (base addr) + register 3 (offset) -> register 4 (target addr)
            2, 1, 3, 4,
            // STORE value from register 2 at address in register 4
            17, 4, 2, 0,
            // LOADMEM from address in register 4 to register 5
            18, 4, 5, 0,
            // HLT
            0, 0, 0, 0,
        ];

        test_vm.run();

        // Verify allocation happened
        assert_eq!(test_vm.heap.len(), 10);
        // Verify the value was stored and loaded correctly
        assert_eq!(test_vm.registers[5], 42);
        // Verify the heap contains the value
        assert_eq!(test_vm.heap[0], 42);
    }

    #[test]
    fn test_store_out_of_bounds() {
        let mut test_vm = VM::new();
        // Try to store without allocating
        test_vm.registers[0] = 100; // Invalid address
        test_vm.registers[1] = 42; // Value
        test_vm.program = vec![17, 0, 1, 0]; // STORE

        let result = test_vm.run_once();
        // Should return false (error)
        assert_eq!(result, false);
    }

    #[test]
    fn test_loadmem_out_of_bounds() {
        let mut test_vm = VM::new();
        // Try to load without allocating
        test_vm.registers[0] = 100; // Invalid address
        test_vm.program = vec![18, 0, 1, 0]; // LOADMEM

        let result = test_vm.run_once();
        // Should return false (error)
        assert_eq!(result, false);
    }
}
