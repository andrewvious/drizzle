use serde;

#[derive(Debug, serde::Deserialize)]
pub struct Forecast {
    pub hourly: Hourly,
}

#[derive(Debug, serde::Deserialize)]
pub struct Hourly {
    pub time: Vec<String>,
    pub precipitation_probability: Vec<u8>,
}

#[derive(Debug)]
pub enum RainLevel {
    Heavy(u8, String),
    Light(u8, String),
}

#[derive(Debug)]
pub enum DrizzleError {
    Http(reqwest::Error),
    NoData,
}

impl std::fmt::Display for DrizzleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DrizzleError::Http(err) => write!(f, "HTTP error: {err}"),
            DrizzleError::NoData => write!(f, "No forecast data returned"),
        }
    }
}

impl From<reqwest::Error> for DrizzleError {
    fn from(err: reqwest::Error) -> Self {
        DrizzleError::Http(err)
    }
}

pub fn is_future_hour(time: &str) -> bool {
    chrono::NaiveDateTime::parse_from_str(time, "%Y-%m-%dT%H:%M")
        .map(|t| t > chrono::Local::now().naive_utc())
        .unwrap_or(false)
}
