# IAM Platform - Technical Design Document

## Project Overview

The IAM (Identity and Access Management) Platform is a backend application developed using Rust, Axum, SQLx, and PostgreSQL. It provides secure authentication and authorization by managing users, organizations, roles, permissions, sessions, API keys, and audit logs.

---

# Technology Stack

- Language: Rust
- Framework: Axum
- Database: PostgreSQL
- ORM/Database Library: SQLx
- Authentication: JWT (JSON Web Token)
- Runtime: Tokio

---

# Project Structure

```
src/
│
├── auth/
├── database/
├── handlers/
├── models/
├── routes/
└── main.rs
```

---

# Architecture

Client
↓

Axum Routes
↓

Handlers
↓

Database Repository
↓

PostgreSQL

---

# Database Tables

- users
- organizations
- memberships
- roles
- permissions
- sessions
- api_keys
- audit_logs

---

# Authentication Flow

1. User registers.
2. Password is stored securely.
3. User logs in.
4. JWT token is generated.
5. Protected APIs validate the JWT token.

---

# Features

- User Registration
- Login
- JWT Authentication
- Organization Management
- Membership Management
- Role Management
- Permission Management
- Session Management
- API Key Management
- Audit Logging

---

# Future Improvements

- Refresh Tokens
- Email Verification
- Password Reset
- Two-Factor Authentication (2FA)
- OAuth Login
- Rate Limiting
- Unit & Integration Tests

---

# Conclusion

The IAM Platform demonstrates a modular backend architecture with secure authentication, authorization, and database integration using modern Rust technologies.