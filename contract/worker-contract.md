# POST /checks

## Fields

**id_url** (int > 0)  
**utc_time_checked** (str)  
**ms_response_time** (int >= 0)  
**http_code** (int >= 100)  
**error** (str)

It will be represented as a list of objects, it'll have at least one element inside.
```json
[
    {
        "id_url": 3,
        "utc_time_checked": "2026-12-23T17:20:00Z",
        "ms_response_time": 124,
        "http_code": 200,
        "error": null
    },
    {
        "id_url": 7,
        "utc_time_checked": "2026-12-25T13:44:25Z",
        "ms_response_time": null,
        "http_code": null,
        "error": "timeout"
    }
]
```

## more informations
If one element is incorrect, the api (in java) must answer with a code that is TBD to say that it cannot answer because an element is not valid. Also, the api must not save anything in the db, else, it'll cause trouble for the whole app.

### id_url
this **field cannot be null**, it'll contain the **id of the url concerned from the db**.

#### example
```json
{
    "id_url": 3,
    ...
}
```

### utc_time_checked
This field **cannot be null** aswell, in there we'll have the time in which we checked the url in the **UTC format using the RFC 3339** convention.

#### Example
```json
{
    ...,
    "utc_time_checked": "2026-12-23T17:20:00Z",
    ...
}
```

### ms_response_time
As the name suggests, the reponse time will be in milliseconds so a simple value. Be careful, this field **could contain null if we encounter an error listed in the error section**.

#### Example
```json
{
    ...,
    "ms_response_time": 124,
    ...
}
```

### http_code
Here, we'll just put the **http code as a value** that we got returned even when everything passed like expected. This field **could also contain null if we encounter an error listed in the error section**. Please check https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Status to get the list of the existants http codes. All the codes between 400 and 599 will be interpreted as errors with slithgly variants because we did in fact acces the site but something came in our way.

#### Here is a list of codes that will needs some operations :
- 400 -> Bad request
- 401 -> Needs to connect so not accessible to the worker
- 403 -> Not allowed, either we do not have the permissions to go here or else the site may have blocked robots from accessing the website
- 404 -> Url not found
- 429 -> Too much visits, we need to add more cooldown between each check
- 500 -> Internal server error
- 502 -> Wrong response from the server
- 503 -> The server is overloaded or it is in maintenance
- 504 -> The server took too long to deliver the answer but we are most likely to stop the connection before this happens letting us with only an error that is listed in the next point.

#### Example
```json
{
    ...,
    "http_code": 200,
    ...
}
```

### error
This one is **more likely to be null** because the only time something will be in here is when we **timeout (= the site takes more than 5 secondes to load) or when the dns does not responds meaning this adress is probably incorrect or when we couldn't have a secure connection or when we got refused right away meaning we tried to go on a closed port or that the server banned us or whatever. Lastly, unknown in case we did not handle this type of error**. The error will be wrote as a **string**.

#### Example
```json
{
    ...,
    "error": "timeout" | "dns" | "ssl" | "refused" | "unknown"
}
```


# GET /targets

## Fields
**id_url** (int > 0)  
**url** (str)
**status** (str)

Be careful, the worker wants several objects, the list could be empty but we still the '[]', then when we'll have some others websites, the worker will want the fields in one object of the list like so :

```json
[
    { "id_url": 3, "url": "https://youtube.com", "status": "UP" },
    { "id_url": 4, "url": "https://github.com", "status": "DOWN" }
]
```

## more informations

### id_url
this **field cannot be null**, it'll contain the **id of the url concerned from the db**.

#### example
```json
{
    "id_url": 3,
    ...
}
```

### url
This field **cannot be null** either and will contain the **url of the website** we want to check according to **its 'id_url' in the db**. We have to check before trying to access the website if the url is correct because we **need the 'http(s)://'** in order to make the worker understand the url, The discord bot will refuse to continue if the url is not typed correctly.

####
```json
{
    ...,
    "url": "https://youtube.com"
}
```

### status
this **field cannot be null**, it'll contain the **current state of the website: {UP | DOWN | UNKNOWN}**

#### example
```json
{
    ...
    "status": "UNKNOWN"
}
```
