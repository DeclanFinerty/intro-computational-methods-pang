/// Abacus module for performing basic arithmetic operations

#[derive(Clone)]
// Represents a single rod on the abacus with upper and lower beads
struct Rod {
    // define features of the rod: number of upper and lower beads
    upper_beads: i32,
    lower_beads: i32,
}

impl Rod {
    // define initial rod
    pub fn new(upper_beads: i32, lower_beads: i32) -> Self {
        Self {
            upper_beads,
            lower_beads,
        }
    }
    // calculate the value of the rod based on the beads
    pub fn value(&self) -> i32 {
        return self.upper_beads * 5 + self.lower_beads;
    }
}



struct Abacus {
    // define features of the abacus: number of rods
    rods: Vec<Rod>,
}
impl Abacus {
    pub fn new(num_rods: usize) -> Self {
        Self {
            rods: vec![Rod::new(0, 0); num_rods],
        }
    }
    // set the number on the abacus by adjusting the beads on each rod
    pub fn set_number(&mut self, number: i32) {
        let mut remaining = number;
        let mut digit;
        for rod in self.rods.iter_mut() {
            digit = remaining % 10;
            rod.upper_beads = digit / 5;
            rod.lower_beads = digit % 5;
            remaining /= 10;
        }
    }
    // return the number on the abacus
    pub fn get_number(&self) -> i32 {
        let mut number = 0;
        for rod in self.rods.iter().rev() {
            number = number * 10 + rod.value();
        }
        return number;
    }

    // add a number to the current number on the abacus
    pub fn add(&mut self, number: i32) {
        let current = self.get_number();
        self.set_number(current + number);
    }

    // subtract a number from the current number on the abacus
    pub fn subtract(&mut self, number: i32) {
        let current = self.get_number();
        self.set_number(current - number);
    }

    // multiply the current number on the abacus by a number
    pub fn multiply(&mut self, number: i32) {
        let current = self.get_number();
        self.set_number(current * number);
    }

    // divide the current number on the abacus by a number
    pub fn divide(&mut self, number: i32) {
        let current = self.get_number();
        self.set_number(current / number);
    }
}


pub fn abacus(equation: &String) {
    // Parse the equation and perform the calculation on the abacus
    let parts: Vec<&str> = equation.split_whitespace().collect();
    let lhs: i32 = parts[0].parse().unwrap();
    let operator = parts[1];
    let rhs: i32 = parts[2].parse().unwrap();

    let mut abacus = Abacus::new(5);
    abacus.set_number(lhs);
    match operator {
        "+" => abacus.add(rhs),
        "-" => abacus.subtract(rhs),
        "*" => abacus.multiply(rhs),
        "/" => abacus.divide(rhs),
        _ => panic!("Unsupported operator"),
    };


    println!(
        "{} {} {} = {}",
        lhs, operator, rhs, abacus.get_number()
    )
    
}

#[cfg(test)]
mod tests {
    use super::*;

    // test the rod initialization
    #[test]
    fn test_rod_initialization() {
        let rod = Rod::new(3, 2);
        assert_eq!(rod.upper_beads, 3);
        assert_eq!(rod.lower_beads, 2);
    }

    // test the initialization of the abacus
    #[test]
    fn test_abacus_initialization() {
        let abacus = Abacus::new(5);
        assert_eq!(abacus.rods.len(), 5);
        for rod in abacus.rods.iter() {
            assert_eq!(rod.upper_beads, 0);
            assert_eq!(rod.lower_beads, 0);
        }
    }

    // test the operations of the abacus
    #[test]
    fn test_abacus_operations() {
        let mut abacus = Abacus::new(5);
        abacus.set_number(12345);
        assert_eq!(abacus.get_number(), 12345);
        abacus.add(5);
        assert_eq!(abacus.get_number(), 12350);
        abacus.subtract(50);
        assert_eq!(abacus.get_number(), 12300);
        abacus.multiply(2);
        assert_eq!(abacus.get_number(), 24600);
        abacus.divide(2);
        assert_eq!(abacus.get_number(), 12300);
    }
}