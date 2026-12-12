import urllib.error
import urllib.request

url = "https://example.com/upload"
headers = {
    "Content-Type": "multipart/form-data; boundary=XyZ",
}
data = """--XyZ\r
Content-Disposition: form-data; name="note"\r
\r
hi \x1B[1m"there"\r
--XyZ--\r
""".encode()

request = urllib.request.Request(url, data=data, headers=headers, method="POST")
try:
    response = urllib.request.urlopen(request)
except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses
    response = error

print(response.status)
print(response.read().decode(errors="replace"))