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
This field **cannot be null** either and will contain the **url of the website** we want to check according to **its 'id_url' in the db**. We have to check before trying to access the website if the url is correct because we **need the 'http(s)://'** in order to make the worker understand the url, The discord bot will refuse to continue if the url is not typed correctly.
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

# GET /targets/{id_url}

Exact same than in the [worker contract](<worker-contract#GET /targets>) but we add the id right after the '/targets'.
