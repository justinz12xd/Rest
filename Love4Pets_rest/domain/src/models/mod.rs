pub mod animal;
pub mod especie;

pub use animal::{Animal, NewAnimal, UpdateAnimal};  // opcional, para re-exportar
pub use especie::{Especie, NewEspecie, UpdateEspecie};
