import json
import urllib.error
import urllib.request

url = "https://example.com/graphql"
headers = {
    "Content-Type": "application/json; charset=utf-8",
}
payload = {
    "__proto__": {
        "polluted": True,
    },
    "0": "zero",
    "big": 9007199254740993,
    "text": 'line\nbreak "q" $x #{y} é',
    "empty": [],
    "nested": [
        [1, 2],
        {
            "a": None,
        },
    ],
    "neg": -1.5e-7,
}
data = json.dumps(payload).encode()

request = urllib.request.Request(url, data=data, headers=headers, method="POST")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))