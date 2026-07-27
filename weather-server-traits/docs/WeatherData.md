# WeatherData

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**station_id** | **String** | Identifier of the reporting weather station. | 
**timestamp** | [**chrono::DateTime::<chrono::Utc>**](DateTime.md) | Instant at which the measurement was taken. | 
**temperature_c** | **f64** | Air temperature in degrees Celsius. | [optional] [default to None]
**humidity_percent** | **f64** | Relative humidity in percent. | [optional] [default to None]
**pressure_hpa** | **f64** | Barometric pressure in hectopascals. | [optional] [default to None]
**wind_speed_ms** | **f64** | Wind speed in metres per second. | [optional] [default to None]
**wind_direction_deg** | **f64** | Wind direction in degrees clockwise from true north. | [optional] [default to None]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


