# Weather api

The purpose of this repo is to create a web API that allows users to add data from weather stations.

## API design

The API specification is written in OPENAPI

### Add data

A post request that allows the caller to add data as a json string.

### Query weather station

A QUERY request that returns a json string

## API implementation

Once the `weather-openapi.yaml` file is written to the description above, run the docker command `docker run --rm -u $USER:$GROUP -v $PWD:/local openapitools/openapi-generator-cli generate -i /local/weather-openapi.yaml -g rust-server -o /local/weather-server-traits/`. Then, in the `app/src/main.rs` import the trait for the server, and implement both functions such that the Add only logs the user input, and the query returns `{"test key": "test value"}` to the user
 
