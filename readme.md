# Rust + PostgreSQL School Database Loader

This project demonstrates a **clean, production-style integration of Rust with a local PostgreSQL database**.
When executed, the Rust program connects to PostgreSQL and inserts structured **school student data**.

The project focuses on:
- Local PostgreSQL setup (pgAdmin / psql)
- Async Rust using `tokio`
- Safe and efficient database access using `tokio-postgres`
- Clean, scalable Rust code structure

---

## 🚀 What This Project Does

- Connects to a **local PostgreSQL database**
- Inserts student records automatically when the Rust program runs
- Generates random 10-digit contact numbers
- Stores real-world structured data:
  - Student Name
  - Parent Name
  - Pending Fees
  - Contact Number

---

## 🧱 Tech Stack

- **Rust**
- **PostgreSQL (local)**
- **tokio (async runtime)**
- **tokio-postgres**
- **rand**

---

## 📂 Project Structure

```text
.
├── src
│   └── main.rs
├── Cargo.toml
├── README.md
└── SCHEMA.md
