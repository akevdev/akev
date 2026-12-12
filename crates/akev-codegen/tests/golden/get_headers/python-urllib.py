import urllib.error
import urllib.request

url = "https://api.example.com/v1/items?page=2&sort=-created"
headers = {
    "Accept": "application/json",
    "Authorization": "Bearer eyJhbGciOiJIUzI1NiJ9.e30.abc",
    "User-Agent": "Akev/1.0",
    "X-Request-Id": "42",
}

request = urllib.request.Request(url, headers=headers, method="GET")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))