# IAM Platform API Documentation

## Base URL

http://localhost:3000

---

# Authentication

## Register User

POST /auth/register

### Request

```json
{
  "name": "Sanjana",
  "email": "sanjana@gmail.com",
  "password": "12345678"
}
```

### Response

```json
{
  "message": "User registered successfully"
}
```

---

## Login

POST /auth/login

### Request

```json
{
  "email": "sanjana@gmail.com",
  "password": "12345678"
}
```

### Response

```json
{
  "token": "<JWT_TOKEN>"
}
```

---

# Organizations

## Create Organization

POST /organizations

## Get Organizations

GET /organizations

## Update Organization

PUT /organizations/{id}

## Delete Organization

DELETE /organizations/{id}

---

# Memberships

POST /memberships

GET /memberships

PUT /memberships/{id}

DELETE /memberships/{id}

---

# Roles

POST /roles

GET /roles

PUT /roles/{id}

DELETE /roles/{id}

---

# Permissions

POST /permissions

GET /permissions

PUT /permissions/{id}

DELETE /permissions/{id}

---

# Sessions

POST /sessions

GET /sessions

DELETE /sessions/{id}

---

# API Keys

POST /api-keys

GET /api-keys

DELETE /api-keys/{id}

---

# Audit Logs

GET /audit-logs