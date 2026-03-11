use std::fs;

fn main() {
    let file = fs::read_to_string("input.txt");
    match file {
        Ok(input) => {
            let mut number_of_safe_reports = 0;
            let mut previous_level: u32 = 0;

            for line in input.lines() {
                let levels = line.split(' ');
                let mut unsafe_level_found = false;

                for (index, level) in levels.enumerate() {
                    let level = level.parse::<u32>().unwrap();
                    if index != 0 {
                        if previous_level.abs_diff(level) > 3 {
                            unsafe_level_found = true;
                            break;
                        };
                    }
                    previous_level = level;
                }

                if !unsafe_level_found {
                    number_of_safe_reports += 1;
                }
            }
            println!("# of safe reports: {}", number_of_safe_reports);
        }
        Err(err) => {
            println!("problem reading input to string: {:#?}", err);
        }
    }
}
