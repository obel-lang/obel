mod destructured_variable;
mod parser;
mod variable;
mod variable_name;

#[cfg(test)]
mod tests;

pub use {destructured_variable::*, variable::*, variable_name::*};
