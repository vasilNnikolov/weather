# weather_api

All URIs are relative to */v1*

Method | HTTP request | Description
------------- | ------------- | -------------
**addWeatherData**](weather_api.md#addWeatherData) | **POST** /weather | Add weather station data
**queryWeatherStation**](weather_api.md#queryWeatherStation) | **GET** /weather | Query a weather station


# **addWeatherData**
> models::AddWeatherDataResponse addWeatherData(weather_data)
Add weather station data

Adds a single measurement reported by a weather station.

### Required Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
  **weather_data** | [**WeatherData**](WeatherData.md)| The measurement to record, as a JSON document. | 

### Return type

[**models::AddWeatherDataResponse**](AddWeatherDataResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **queryWeatherStation**
> std::collections::HashMap<String, String> queryWeatherStation(station_id, optional)
Query a weather station

Returns the measurements recorded by a weather station, optionally restricted to a time window.

### Required Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
  **station_id** | **String**| Identifier of the weather station to query. | 
 **optional** | **map[string]interface{}** | optional parameters | nil if no parameters

### Optional Parameters
Optional parameters are passed through a map[string]interface{}.

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **station_id** | **String**| Identifier of the weather station to query. | 
 **from** | **chrono::DateTime::<chrono::Utc>**| Only return measurements taken at or after this instant. | 
 **to** | **chrono::DateTime::<chrono::Utc>**| Only return measurements taken at or before this instant. | 

### Return type

[**std::collections::HashMap<String, String>**](string.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

