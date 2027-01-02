# POST /targets

## Fields
**url** (str)

No list this time, only one element.

```json
{ 
    "url": "https://github.com"
}
```

## more informations

### url
This field **cannot be null** either and will contain the **url of the website** we want to check according to **its 'id_url' in the db**. We have to check before trying to access the website if the url is correct because we **need the 'http(s)://'** in order to make the worker understand the url, **The api will refuse to continue** if the **url is not typed correctly**, then the the **api must answer** with the code associated with this below and the bot will answer.
As for the **codes the api must** return back to the bot:

| Meaning | Code |
|---|---|
| Everything OK | 201 |
| Url not written correctly | 400 |
| Website already in the db | 409 |
| A problem occured | 500 |

#### Example
```json
{
    "url": "https://youtube.com"
}
```

# DELETE /targets/{id_url}

## Fields
There will be **no field** in this request, the id will be in the **url itself**.

## more informations

### id
**Cannot be null**, the url will contain the **id** of the webiste to **remove** from the db. The api must return an http code to state what happened from the codes listed below: 

| Meaning | Code |
|---|---|
| The website got removed | 200 |
| The website does not exist in the db | 404 |
| A problem occured | 500 |

# GET /targets/{id_url}/incidents

## Fields
**started_at** (str)
**resolved_at** (str)
**duration_sec** (int >= 0)
**reason** (str)

**List** of elements. The api must answer with the **list of incidents** that happened **between the moment the GET method has been sent and 14 days before.**
If an incident is still happening and started 14+ days before, it should be sent by the api aswell.
If there is no incident to inform the user, the api must send back an empty list `[]`.
The api must respond the list in order of the most recent first.

| Meaning | Code |
|---|---|
| Everything OK | 200 |
| The website does not exist in the db | 404 |
| A problem occured | 500 |

```json
[
  {
    "started_at": "2027-01-02T18:59:00Z",
    "resolved_at": null,
    "duration_sec": null,
    "reason": "dns"
  },

  {
    "started_at": "2026-12-23T17:20:00Z",
    "resolved_at": "2026-12-23T23:20:00Z",
    "duration_sec": 21600,
    "reason": "unknown"
  }
]
```

## more informations

### started_at

**Cannot be null**. **Time** like described in the [worker-contract](<worker-contract#utc_time_checked>) and shown in the example above.

#### Example
```json
[
  {
    "started_at": "2026-12-23T17:20:00Z",
    ...
  },
  (...)
]
```

### resolved_at

**Can be null** if the website is **still down**, It'll also contain the date at which **the incident got resolved** in as a string format.

#### Example 

```json
[
  {
    ...
    "resolved_at": null,
    ...
  },

  {
    ...
    "resolved_at": "2026-12-23T17:20:00Z",
    ...
  },

  (...)
]
```

### duration_sec

**Can be null** if we the website **is still down**, else, it'll contain **the numbers of seconds the website has been down for**.

#### Example 

```json
[
  {
    ...
    "duration_sec": 1500,
    ...
  },

  {
    ...
    "duration_sec": null,
    ...
  },

  (...)
]
```

### reason

**Cannot be null** cuz we know right away the reason it's down for (normally). Else, it'll contain the reason of why the site has been down like listed in the [error section of the worker](worker-contract#error) or it could be an **http code**.

#### Example

```json
[
  {
    ...
    "reason": "503"
  },

  {
    ...
    "reason": "dns"
  },

  {
    ...
    "reason": "unknown"
  },

  (...)
]
```
