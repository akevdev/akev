import urllib.error
import urllib.parse
import urllib.request

url = "https://example.com/login"
headers = {
    "Content-Type": "application/x-www-form-urlencoded",
    "Cookie": "session=abc123; theme=dark",
    "Origin": "https://example.com",
}
payload = {
    "user": "ann@example.com",
    "password": "p@ss w0rd!",
    "remember": "on",
}
data = urllib.parse.urlencode(payload).encode()

request = urllib.request.Request(url, data=data, headers=headers, method="POST")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))