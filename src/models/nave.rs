use std::fmt;

use super::api::NaveApi;
use super::recurso::Entity;
use super::{extrair_id, extrair_ids, parse_numero, parse_texto_opcional};

#[derive(Debug, Clone, Default)]
pub struct Nave {
    pub id: usize,
    pub name: String,
    pub model: String,
    pub manufacturer: String,
    pub cost_in_credits: Option<u64>,
    pub length: Option<f64>,
    pub max_atmosphering_speed: Option<f64>,
    pub crew: Option<u32>,
    pub passengers: Option<u32>,
    pub cargo_capacity: Option<u64>,
    pub consumables: Option<String>,
    pub hyperdrive_rating: Option<f64>,
    pub mglt: Option<u32>,
    pub starship_class: String,
    pub pilot_ids: Vec<usize>,
    pub film_ids: Vec<usize>,
    pub alcance_salto: f64,
    pub url: String,
}

impl From<NaveApi> for Nave {
    fn from(api: NaveApi) -> Self {
        let hyperdrive_rating = parse_numero(&api.hyperdrive_rating);
        let alcance_salto = calcular_alcance_salto(hyperdrive_rating);

        Self {
            id: extrair_id(&api.url).unwrap_or(0),
            name: api.name,
            model: api.model,
            manufacturer: api.manufacturer,
            cost_in_credits: parse_numero(&api.cost_in_credits),
            length: parse_numero(&api.length),
            max_atmosphering_speed: parse_numero(&api.max_atmosphering_speed),
            crew: parse_numero(&api.crew),
            passengers: parse_numero(&api.passengers),
            cargo_capacity: parse_numero(&api.cargo_capacity),
            consumables: parse_texto_opcional(&api.consumables),
            hyperdrive_rating,
            mglt: parse_numero(&api.mglt),
            starship_class: api.starship_class,
            pilot_ids: extrair_ids(&api.pilots),
            film_ids: extrair_ids(&api.films),
            alcance_salto,
            url: api.url,
        }
    }
}

fn calcular_alcance_salto(hyperdrive_rating: Option<f64>) -> f64 {
    const ALCANCE_BASE: f64 = 106.7;

    match hyperdrive_rating {
        // Na SWAPI, quanto menor o hyperdrive_rating, melhor a nave (ex: 0.5 > 1.0 > 2.0)
        Some(rating) if rating > 0.0 => ALCANCE_BASE / rating,
        _ => ALCANCE_BASE / 10.0,
    }
}

impl Entity for Nave {
    fn name(&self) -> &str {
        &self.name
    }

    fn id(&self) -> usize {
        self.id
    }
}

impl fmt::Display for Nave {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} (modelo: {}, classe: {})",
            self.name, self.model, self.starship_class
        )
    }
}
