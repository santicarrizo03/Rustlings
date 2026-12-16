struct ColorRegularStruct {
    // TODO: Add the fields that the test `regular_structs` expects.
    // What types should the fields have? What are the minimum and maximum values for RGB colors?
    red: u8,
    green: u8,
    blue: u8,
}
// Regular structs are the most common type of struct in Rust. They are defined with named fields, which can be of different types. In this case, the `ColorRegularStruct` has three fields: `red`, `green`, and `blue`, all of which are of type `u8`. The `u8` type is an unsigned 8-bit integer, which can hold values from 0 to 255, making it suitable for representing RGB color values. 
// 0 <= u8 <= 255

struct ColorTupleStruct(u8, u8, u8);
// Tuple structs are similar to regular structs, but they don't have named fields. Instead, they have a fixed number of fields, which are accessed by their index. In this case, the `ColorTupleStruct` has three fields, all of which are of type `u8`. The fields can be accessed using dot notation with the index of the field (e.g., `color.0`, `color.1`, `color.2`).


#[derive(Debug)]
struct UnitStruct;
// Unit structs are a special type of struct that have no fields. They are often used as markers or to implement traits for a type without storing any data. In this case, the `UnitStruct` doesn't have any fields, but it can still be instantiated and used in the code. The `#[derive(Debug)]` attribute allows the unit struct to be printed using the `{:?}` format specifier.

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_structs() {
        // TODO: Instantiate a regular struct.
        // let green =
        let green = ColorRegularStruct {
            red: 0,
            green: 255,
            blue: 0,
        };

        assert_eq!(green.red, 0);
        assert_eq!(green.green, 255);
        assert_eq!(green.blue, 0);
    }

    #[test]
    fn tuple_structs() {
        // TODO: Instantiate a tuple struct.
        // let green =
        let green = ColorTupleStruct(0, 255, 0);

        assert_eq!(green.0, 0);
        assert_eq!(green.1, 255);
        assert_eq!(green.2, 0);
    }

    #[test]
    fn unit_structs() {
        // TODO: Instantiate a unit struct.
        // let unit_struct =
        let unit_struct = UnitStruct;
        let message = format!("{unit_struct:?}s are fun!");

        assert_eq!(message, "UnitStructs are fun!");
    }
}
