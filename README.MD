# IAM Platform

A beginner-friendly **Identity and Access Management (IAM)** backend built with **Rust**, **Axum**, **PostgreSQL**, and **SQLx**.

The project demonstrates authentication, authorization, organization management, role-based access control, API key management, session management, and audit logging using a modular Rust architecture.

---

# Features

- User Registration
- User Login
- JWT Authentication
- Organization Management
- Membership Management
- Role Management
- Permission Management
- Session Management
- API Key Management
- Audit Logs
- PostgreSQL Database Integration
- SQLx Queries
- Database Migrations
- Docker Support
- Unit & Integration Test Structure
- Modular Project Architecture

---

# Tech Stack

| Technology | Purpose |
|------------|---------|
| Rust | Programming Language |
| Axum | Web Framework |
| Tokio | Async Runtime |
| PostgreSQL | Database |
| SQLx | Database Access |
| JWT | Authentication |
| Docker | Containerization |

---

# Project Structure

```
iam-platform/
│
├── src/
│   ├── auth/
│   ├── database/
│   ├── handlers/
│   ├── models/
│   ├── routes/
│   └── main.rs
│
├── migrations/
├── tests/
├── API_DOCUMENTATION.md
├── TECHNICAL_DESIGN.md
├── Dockerfile
├── docker-compose.yml
├── README.md
├── Cargo.toml
└── .gitignore
```

---

# Database Tables

- Users
- Organizations
- Memberships
- Roles
- Permissions
- Sessions
- API Keys
- Audit Logs

---

# Authentication Flow

1. Register User
2. Login User
3. Generate JWT Token
4. Access Protected Routes
5. Validate User Permissions

---

# API Endpoints

## Authentication

- POST `/auth/register`
- POST `/auth/login`

## Organizations

- GET `/organizations`
- POST `/organizations`
- PUT `/organizations/{id}`
- DELETE `/organizations/{id}`

## Memberships

- GET `/memberships`
- POST `/memberships`
- PUT `/memberships/{id}`
- DELETE `/memberships/{id}`

## Roles

- GET `/roles`
- POST `/roles`

## Permissions

- GET `/permissions`
- POST `/permissions`

## Sessions

- GET `/sessions`
- POST `/sessions`

## API Keys

- GET `/api-keys`
- POST `/api-keys`

## Audit Logs

- GET `/audit-logs`

---

# Getting Started

## Clone the Repository

```bash
git clone <repository-url>
cd iam-platform
```

## Configure Environment

Create a `.env` file:

```
DATABASE_URL=postgres://postgres:password@localhost:5432/iam_platform
PORT=3000
JWT_SECRET=your_secret_key
```

## Run Database Migrations

```bash
cargo install sqlx-cli
sqlx migrate run
```

## Run the Project

```bash
cargo run
```

The server will start at:

```
http://127.0.0.1:3000
```

---

# Running Tests

```bash
cargo test
```

---

# Docker

Build and start the application:

```bash
docker compose up --build
```

---

# Documentation

Additional documentation included in this repository:

- `API_DOCUMENTATION.md`
- `TECHNICAL_DESIGN.md`

---

# Future Improvements

- Refresh Tokens
- OAuth Authentication
- Email Verification
- Password Reset
- Two-Factor Authentication (2FA)
- Swagger/OpenAPI
- Improved Authorization Engine
- Enhanced Test Coverage

---

# Learning Outcomes

This project demonstrates:

- Backend development with Rust
- REST API development using Axum
- PostgreSQL integration using SQLx
- JWT-based authentication
- Modular project architecture
- Docker containerization
- Database migrations
- Software documentation

---

# Author

**Sanjana Pattnaik**

Rust IAM Platform Project