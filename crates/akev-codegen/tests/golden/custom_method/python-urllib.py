import urllib.error
import urllib.request

url = "http://cache.local:8080/a/../b/[1]?x={y}"
headers = {
    "Host": "example.com",
    "X-Dup": "one, two",
    "X-Empty": "",
}
data = "plain body without a content type".encode()

# Note: urllib adds Content-Type: application/x-www-form-urlencoded to a request with a body and no Content-Type.
request = urllib.request.Request(url, data=data, headers=headers, method="purge")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))