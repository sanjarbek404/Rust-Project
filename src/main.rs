use clap::{Parser, Subcommand};
use colored::*;
use reqwest::Client;
use serde::Deserialize;
use std::env;

#[derive(Parser)]
#[command(name = "weather_app")]
#[command(about = "A modern weather CLI app")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Get current weather for a city
    Current { city: String },
    /// Get 5-day weather forecast for a city
    Forecast { city: String },
}

#[derive(Deserialize)]
struct CurrentWeatherResponse {
    name: String,
    main: Main,
    weather: Vec<Weather>,
    wind: Wind,
}

#[derive(Deserialize)]
struct ForecastResponse {
    list: Vec<ForecastItem>,
    city: City,
}

#[derive(Deserialize)]
struct ForecastItem {
    dt_txt: String,
    main: Main,
    weather: Vec<Weather>,
}

#[derive(Deserialize)]
struct City {
    name: String,
}

#[derive(Deserialize)]
struct Main {
    temp: f64,
    humidity: u32,
    pressure: f64,
}

#[derive(Deserialize)]
struct Weather {
    description: String,
    main: String,
}

#[derive(Deserialize)]
struct Wind {
    speed: f64,
}

async fn get_current_weather(city: &str, api_key: &str) -> Result<CurrentWeatherResponse, Box<dyn std::error::Error>> {
    let url = format!(
        "http://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric",
        city, api_key
    );
    let client = Client::new();
    let resp = client.get(&url).send().await?;
    let weather: CurrentWeatherResponse = resp.json().await?;
    Ok(weather)
}

async fn get_forecast(city: &str, api_key: &str) -> Result<ForecastResponse, Box<dyn std::error::Error>> {
    let url = format!(
        "http://api.openweathermap.org/data/2.5/forecast?q={}&appid={}&units=metric",
        city, api_key
    );
    let client = Client::new();
    let resp = client.get(&url).send().await?;
    let forecast: ForecastResponse = resp.json().await?;
    Ok(forecast)
}

fn display_current_weather(weather: &CurrentWeatherResponse) {
    println!("{}", format!("🌤️  Current Weather in {}", weather.name).bold().blue());
    println!("Temperature: {:.1}°C", weather.main.temp);
    println!("Humidity: {}%", weather.main.humidity);
    println!("Pressure: {:.0} hPa", weather.main.pressure);
    println!("Wind Speed: {:.1} m/s", weather.wind.speed);
    println!("Conditions: {}", weather.weather[0].description.to_uppercase().yellow());
}

fn display_forecast(forecast: &ForecastResponse) {
    println!("{}", format!("📅 5-Day Forecast for {}", forecast.city.name).bold().green());
    for item in &forecast.list {
        if item.dt_txt.contains("12:00:00") { // Show midday forecasts
            println!("{}: {:.1}°C, {}", item.dt_txt.split(' ').next().unwrap(), item.main.temp, item.weather[0].description.cyan());
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok(); // Load .env file if it exists

    let api_key = env::var("OPENWEATHER_API_KEY")
        .map_err(|_| "Please set OPENWEATHER_API_KEY environment variable or create a .env file")?;

    let cli = Cli::parse();

    match cli.command {
        Commands::Current { city } => {
            match get_current_weather(&city, &api_key).await {
                Ok(weather) => display_current_weather(&weather),
                Err(e) => eprintln!("{}", format!("Error fetching weather: {}", e).red()),
            }
        }
        Commands::Forecast { city } => {
            match get_forecast(&city, &api_key).await {
                Ok(forecast) => display_forecast(&forecast),
                Err(e) => eprintln!("{}", format!("Error fetching forecast: {}", e).red()),
            }
        }
    }

    Ok(())
}