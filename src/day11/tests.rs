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

#[cfg(test)]
mod tests {

    use crate::day11::*;

    fn get_test_directory() -> std::path::PathBuf {
        let test_dir_str = std::env::var("AOC_2026_TEST_DIRECTORY").expect(
            "Test executable expects AOC_2026_TEST_DIRECTORY to be set in order to find test data.",
        );

        std::path::Path::new(&test_dir_str)
            .canonicalize()
            .expect("The test directory must exist.")
    }

    #[test]
    fn program_empty() {
        let system = make_accumulator(2026);
        let prog = program(Vec::new());
        assert_eq!(prog.execute(system).acc, 2026)
    }

    #[test]
    fn simple_add() {
        let system = make_accumulator(2026);
        let prog = program(vec![add(26)]);
        assert_eq!(prog.execute(system).acc, 2052)
    }

    #[test]
    fn conditioned_add_1() {
        let system = make_accumulator(2026);
        let prog = program(vec![conditioned(
            add(26),
            ConditionOperator::GreaterThan,
            2020,
        )]);
        assert_eq!(prog.execute(system).acc, 2052)
    }

    #[test]
    fn conditioned_add_2() {
        let system = make_accumulator(2026);
        let prog = program(vec![conditioned(
            add(26),
            ConditionOperator::LessThan,
            2020,
        )]);
        assert_eq!(prog.execute(system).acc, 2026)
    }

    #[test]
    fn conditioned_add_3() {
        let prog = program(vec![
            add(10),
            conditioned(add(20), ConditionOperator::LessThan, 2020),
            add(30),
        ]);

        let system1 = make_accumulator(2020);
        assert_eq!(prog.execute(system1).acc, 2060);

        let system2 = make_accumulator(2000);
        assert_eq!(prog.execute(system2).acc, 2060)
    }

    #[test]
    fn example() {
        /*
           acc = acc + 48 if acc < 460
           acc = 1538 - acc
           acc = 2109 - acc if acc > 1055
           acc = acc + 513
           acc = acc + -8 if acc > 1554
           acc = 3937 - acc
           acc = 4773 - acc if acc > 2385
           acc = acc + 1 if acc > 2380
           acc = 4765 - acc if acc < 2382
           acc = acc + -1 if acc < 2384
           acc = 4769 - acc if acc < 2385
           acc = acc + -359
        */
        let prog = program(vec![
            conditioned(add(48), ConditionOperator::LessThan, 460),
            subtract(1538),
            conditioned(subtract(2109), ConditionOperator::GreaterThan, 1055),
            add(513),
            conditioned(add(-8), ConditionOperator::GreaterThan, 1554),
            subtract(3937),
            conditioned(subtract(4773), ConditionOperator::GreaterThan, 2385),
            conditioned(add(1), ConditionOperator::GreaterThan, 2380),
            conditioned(subtract(4765), ConditionOperator::LessThan, 2382),
            conditioned(add(-1), ConditionOperator::LessThan, 2384),
            conditioned(subtract(4769), ConditionOperator::LessThan, 2385),
            add(-359),
        ]);

        let system1 = make_accumulator(2026);
        assert_eq!(prog.execute(system1).acc, 3545);
    }

    #[test]
    fn input_file_1() {
        let mut path = get_test_directory();
        path.push("day11");
        path.push("test1.txt");

        let buffer = std::fs::read_to_string(path).expect("Unable to read test file.");
        let prog: Box<dyn Instruction> = buffer
            .parse()
            .expect("Unable to parse the program from the file.");

        let system1 = make_accumulator(2026);
        assert_eq!(prog.execute(system1).acc, 2026 + 202);
    }

    #[test]
    fn input_file_2() {
        let mut path = get_test_directory();
        path.push("day11");
        path.push("test2.txt");

        let buffer = std::fs::read_to_string(path).expect("Unable to read test file.");
        let prog: Box<dyn Instruction> = buffer
            .parse()
            .expect("Unable to parse the program from the file.");

        let system1 = make_accumulator(2026);
        assert_eq!(prog.execute(system1).acc, 200 - (2026 + 202));
    }

    #[test]
    fn input_file_3() {
        let mut path = get_test_directory();
        path.push("day11");
        path.push("test3.txt");

        let buffer = std::fs::read_to_string(path).expect("Unable to read test file.");
        let prog: Box<dyn Instruction> = buffer
            .parse()
            .expect("Unable to parse the program from the file.");

        let system1 = make_accumulator(2026);
        assert_eq!(prog.execute(system1).acc, 3545);
    }

    #[test]
    fn coexecute_input_file_3() {
        let mut path = get_test_directory();
        path.push("day11");
        path.push("test3.txt");

        let buffer = std::fs::read_to_string(path).expect("Unable to read test file.");
        let prog: Box<dyn Instruction> = buffer
            .parse()
            .expect("Unable to parse the program from the file.");

        let system1 = make_accumulator(2026);
        let mut costates = prog.coexecute(vec![system1]);
        costates.sort();

        let expected_costates: Vec<Accumulator> = vec![
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ]
        .into_iter()
        .map(make_accumulator)
        .collect();

        assert_eq!(expected_costates, costates);
    }
}
