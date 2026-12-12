import json
import urllib.error
import urllib.request

url = "https://api.example.com/v1/users"
headers = {
    "Content-Type": "application/json",
    "Accept": "application/json",
}
payload = {
    "name": "Ann O'Neil",
    "age": 34,
    "admin": False,
    "tags": ["a", "b"],
    "address": {
        "city": "Zürich",
        "zip": None,
    },
    "score": 9.5,
    "meta": {},
}
data = json.dumps(payload).encode()

request = urllib.request.Request(url, data=data, headers=headers, method="POST")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))