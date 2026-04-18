# Weather App

A modern command-line weather application written in Rust that fetches current weather data and 5-day forecasts using the OpenWeatherMap API.

## Features

- Asynchronous HTTP requests using Tokio and Reqwest
- JSON parsing with Serde
- Beautiful colored output
- Support for current weather and 5-day forecast
- Environment variable configuration for API key
- Modern CLI with Clap

## Prerequisites

- Rust (install from https://rustup.rs/)
- An API key from OpenWeatherMap (free at https://openweathermap.org/api)

## Setup

1. Clone or download this project.
2. Create a `.env` file in the project root and add your API key:
   ```
   OPENWEATHER_API_KEY=your_actual_api_key_here
   ```
   Alternatively, set the environment variable: `set OPENWEATHER_API_KEY=your_key`
3. Build the project: `cargo build --release`

## Usage

### Current Weather
```bash
cargo run --release current "London"
```

### 5-Day Forecast
```bash
cargo run --release forecast "London"
```

### Help
```bash
cargo run --release --help
```

Example output for current weather:
```
🌤️  Current Weather in London
Temperature: 15.2°C
Humidity: 72%
Pressure: 1013 hPa
Wind Speed: 3.5 m/s
Conditions: CLEAR SKY
```

## Troubleshooting

- If you get an API error, ensure your API key is correct and has not exceeded the free tier limits.
- Make sure you have an internet connection for API requests.
- The forecast shows midday data for each day.

## Dependencies

- `tokio`: Asynchronous runtime
- `reqwest`: HTTP client
- `serde`: Serialization framework
- `clap`: Command-line argument parser
- `dotenvy`: Environment variable loader
- `colored`: Terminal color output