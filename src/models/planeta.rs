use std::fmt;

use super::api::PlanetaApi;
use super::recurso::Entity;
use super::{extrair_id, extrair_ids, parse_lista, parse_numero};

#[derive(Debug, Clone)]
pub struct Planeta {
    pub id: usize,
    pub name: String,
    pub rotation_period: Option<f64>,
    pub orbital_period: Option<f64>,
    pub diameter: Option<f64>,
    pub climate: Vec<String>,
    pub gravity: Option<f64>,
    pub terrain: Vec<String>,
    pub surface_water: Option<f64>,
    pub population: Option<u64>,
    pub resident_ids: Vec<usize>,
    pub film_ids: Vec<usize>,
    pub url: String,
    pub coords: (f64, f64, f64),
}

impl From<PlanetaApi> for Planeta {
    fn from(api: PlanetaApi) -> Self {
        let id = extrair_id(&api.url).unwrap_or(0);
        let rotation_period = parse_numero(&api.rotation_period);
        let orbital_period = parse_numero(&api.orbital_period);
        let diameter = parse_numero(&api.diameter);
        let gravity = parse_numero(&api.gravity);
        let surface_water = parse_numero(&api.surface_water);

        let coords = calcular_coordenadas_3d(
            id,
            orbital_period,
            rotation_period,
            diameter,
            gravity,
            surface_water,
        );

        Self {
            id,
            name: api.name,
            rotation_period,
            orbital_period,
            diameter,
            climate: parse_lista(&api.climate),
            gravity,
            terrain: parse_lista(&api.terrain),
            surface_water,
            population: parse_numero(&api.population),
            resident_ids: extrair_ids(&api.residents),
            film_ids: extrair_ids(&api.films),
            url: api.url,
            coords,
        }
    }
}

fn calcular_coordenadas_3d(
    id: usize,
    orbital_period: Option<f64>,
    rotation_period: Option<f64>,
    diameter: Option<f64>,
    gravity: Option<f64>,
    surface_water: Option<f64>,
) -> (f64, f64, f64) {
    const FALLBACK: f64 = 67.0;

    let x = orbital_period.unwrap_or(FALLBACK) + (id as f64) * 3.0;
    let y = rotation_period.unwrap_or(FALLBACK * 0.8) * 10.0 + gravity.unwrap_or(1.0) * 50.0;
    let z = diameter.unwrap_or(FALLBACK * 1.2) / 50.0 + surface_water.unwrap_or(0.0);

    (x, y, z)
}

impl Planeta {
    pub fn distancia_3d(&self, outro: &Self) -> f64 {
        let dx = self.coords.0 - outro.coords.0;
        let dy = self.coords.1 - outro.coords.1;
        let dz = self.coords.2 - outro.coords.2;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

impl Entity for Planeta {
    fn name(&self) -> &str {
        &self.name
    }

    fn id(&self) -> usize {
        self.id
    }
}

impl fmt::Display for Planeta {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let clima = if self.climate.is_empty() {
            "desconhecido".to_string()
        } else {
            self.climate.join(", ")
        };
        let populacao = self
            .population
            .map_or_else(|| "desconhecida".to_string(), |p| p.to_string());
        write!(
            f,
            "{} (clima: {}, população: {})",
            self.name, clima, populacao
        )
    }
}
