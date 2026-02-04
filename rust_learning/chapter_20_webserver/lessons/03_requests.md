# Lesson 3: Validating Requests and Responses

## 🎯 HTTP Request Format
```
GET / HTTP/1.1
Host: 127.0.0.1:7878
User-Agent: Mozilla/5.0
Accept: */*
```

## 🎯 HTTP Response Format
```
HTTP/1.1 200 OK
Content-Length: 13

Hello, world!
```

## 🔍 Parsing Requests
```rust
let request_line = String::from_utf8_lossy(&buffer[..]);
let first_line = request_line.lines().next().unwrap_or("");

match first_line {
    "GET / HTTP/1.1" => serve_file("index.html"),
    "GET /sleep HTTP/1.1" => {
        thread::sleep(Duration::from_secs(5));
        serve_file("index.html")
    }
    _ => serve_404(),
}
```

## ✅ Valid Responses
- **200 OK**: Success
- **404 NOT FOUND**: Page doesn't exist
- **500 INTERNAL SERVER ERROR**: Server error

## 📝 Create HTML Files
**hello.html:**
```html
<!DOCTYPE html>
<html>
<head><title>Hello!</title></head>
<body>
    <h1>Hello from Rust!</h1>
    <p>This is a simple web server.</p>
</body>
</html>
```

**404.html:**
```html
<!DOCTYPE html>
<html>
<head><title>404</title></head>
<body>
    <h1>404 - Page Not Found</h1>
    <p>Sorry, the page you requested doesn't exist.</p>
</body>
</html>
```
