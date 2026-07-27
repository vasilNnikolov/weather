//! Weather API server.
//!
//! Binds the `Api` trait generated from `weather-openapi.yaml` (crate
//! `openapi_client`, in `../weather-server-traits`) to a hyper server.

use std::collections::HashMap;
use std::marker::PhantomData;
use std::net::SocketAddr;

use async_trait::async_trait;
use hyper::server::conn::http1;
use hyper::service::Service as _;
use hyper_util::rt::TokioIo;
use log::info;
use swagger::auth::MakeAllowAllAuthenticator;
use swagger::{ApiError, EmptyContext, Has, XSpanIdString};
use tokio::net::TcpListener;

use openapi_client::server::MakeService;
use openapi_client::{AddWeatherDataResponse, Api, QueryWeatherStationResponse, models};

/// Implementation of the generated `Api` trait.
struct Server<C> {
    marker: PhantomData<C>,
}

impl<C> Server<C> {
    fn new() -> Self {
        Server {
            marker: PhantomData,
        }
    }
}

impl<C> Clone for Server<C> {
    fn clone(&self) -> Self {
        Self::new()
    }
}

#[async_trait]
impl<C> Api<C> for Server<C>
where
    C: Has<XSpanIdString> + Send + Sync,
{
    /// Add weather station data.
    ///
    /// Only logs the input, as specified in the README.
    async fn add_weather_data(
        &self,
        weather_data: models::WeatherData,
        context: &C,
    ) -> Result<AddWeatherDataResponse, ApiError> {
        info!(
            "add_weather_data({:?}) - X-Span-ID: {:?}",
            weather_data,
            context.get().0.clone()
        );

        Ok(AddWeatherDataResponse::TheMeasurementWasAccepted(
            models::AddWeatherDataResponse::new("accepted".to_string()),
        ))
    }

    /// Query a weather station.
    ///
    /// Always returns `{"test key": "test value"}`, as specified in the README.
    async fn query_weather_station(
        &self,
        station_id: String,
        from: Option<chrono::DateTime<chrono::Utc>>,
        to: Option<chrono::DateTime<chrono::Utc>>,
        context: &C,
    ) -> Result<QueryWeatherStationResponse, ApiError> {
        info!(
            "query_weather_station({:?}, {:?}, {:?}) - X-Span-ID: {:?}",
            station_id,
            from,
            to,
            context.get().0.clone()
        );

        let mut result = HashMap::new();
        result.insert("test key".to_string(), "test value".to_string());

        Ok(QueryWeatherStationResponse::TheQueryResult(result))
    }
}

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let addr: SocketAddr = "127.0.0.1:8080".parse().expect("invalid bind address");
    let listener = TcpListener::bind(&addr).await.expect("failed to bind");

    let service = MakeService::new(Server::new());
    let service = MakeAllowAllAuthenticator::new(service, "anonymous");
    let service = openapi_client::server::context::MakeAddContext::<_, EmptyContext>::new(service);

    info!("Listening on http://{}{}", addr, openapi_client::BASE_PATH);

    loop {
        let (tcp_stream, _peer) = match listener.accept().await {
            Ok(conn) => conn,
            Err(err) => {
                log::warn!("Failed to accept connection: {err}");
                continue;
            }
        };

        let service = match service.call(addr).await {
            Ok(service) => service,
            Err(err) => {
                log::warn!("Failed to build service for connection: {err}");
                continue;
            }
        };

        tokio::spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(TokioIo::new(tcp_stream), service)
                .await
            {
                log::warn!("Error serving connection: {err:?}");
            }
        });
    }
}
