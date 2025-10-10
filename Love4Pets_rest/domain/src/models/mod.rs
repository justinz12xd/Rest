pub mod animal;
pub mod campania;
pub mod especie;
pub mod supervisor;
pub mod usuario;
pub mod causa_urgente;
pub mod voluntario;


pub use animal::{Animal, NewAnimal, UpdateAnimal}; 
pub use campania::{Campania, NewCampania, UpdateCampania};  
pub use especie::{Especie, NewEspecie, UpdateEspecie};
pub use causa_urgente::{CausaUrgente, NewCausaUrgente, UpdateCausaUrgente};
pub use supervisor::{Supervisor, NewSupervisor, UpdateSupervisor};
