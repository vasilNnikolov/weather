# Weather api

The purpose of this repo is to create a web API that allows users to add data from weather stations.

## API design

The API specification is outlined below, and translated into `JSON Schema`:

### POST/addData

A POST request that allows the caller to add data as a json string. Returns a JSON object that is either `{'status': 'ok'}` or `{'status': 'error', 'error': {...}}` where the error can be any valid JSON object.

### QUERY/weatherStation

A QUERY request that returns a json string

