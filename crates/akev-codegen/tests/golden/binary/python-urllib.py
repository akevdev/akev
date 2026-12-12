import base64
import urllib.error
import urllib.request

url = "https://upload.example.com/files/logo.png"
headers = {
    "Content-Type": "image/png",
    "X-Upload-Token": "t0k3n",
}
data = base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJ//4iJ1w=")

request = urllib.request.Request(url, data=data, headers=headers, method="PUT")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))