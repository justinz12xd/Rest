use axum::{Json};
use domain::models::animal::{Animal, NewAnimal, UpdateAnimal};
use uuid::Uuid;

pub async fn get_animals() -> Json<Vec<Animal>> {
    let animals = vec![
        Animal {
            id_animal: Uuid::new_v4(),
            nombre: "Firulais".into(),
            id_especie: Some(Uuid::new_v4()),
            especie: Some("Perro".into()),
            edad: Some(3),
            estado: Some("Saludable".into()),
            descripcion: Some("Un perro muy amigable y juguetón".into()),
            fotos: Some(vec!["foto1.jpg".into(), "foto2.jpg".into()]),
            estado_adopcion: Some("Disponible".into()),
            id_refugio: Some(Uuid::new_v4()),
        },
        Animal {
            id_animal: Uuid::new_v4(),
            nombre: "Michi".into(),
            id_especie: Some(Uuid::new_v4()),
            especie: Some("Gato".into()),
            edad: Some(2),
            estado: Some("Saludable".into()),
            descripcion: Some("Un gato tranquilo y cariñoso".into()),
            fotos: Some(vec!["foto3.jpg".into()]),
            estado_adopcion: Some("Disponible".into()),
            id_refugio: Some(Uuid::new_v4()),
        },
    ];
    Json(animals)
}
