pub mod animal;
pub mod campania;
pub mod especie;
pub mod supervisor;
pub mod usuario;
pub mod causa_urgente;
pub mod tipo_campania;
pub mod voluntario;
pub mod publicacion;
pub mod adopcion;


pub use animal::{Animal, NewAnimal, UpdateAnimal}; 
pub use campania::{Campania, NewCampania, UpdateCampania};  
pub use especie::{Especie, NewEspecie, UpdateEspecie};
pub use causa_urgente::{CausaUrgente, NewCausaUrgente, UpdateCausaUrgente};
pub use tipo_campania::{TipoCampania, NewTipoCampania, UpdateTipoCampania};
pub use supervisor::{Supervisor, NewSupervisor, UpdateSupervisor};
pub use publicacion::{Publicacion, NewPublicacion, UpdatePublicacion};
pub use voluntario::{Voluntario, NewVoluntario, UpdateVoluntario};
pub use adopcion::{Adopcion, NewAdopcion, UpdateAdopcion};
