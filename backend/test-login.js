fetch('http://localhost:3000/auth/login', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ email: 'admin@ciacems.com', password: 'admin123' })
})
.then(async res => {
  console.log("STATUS:", res.status);
  console.log("BODY:", await res.text());
})
.catch(err => console.error(err));
