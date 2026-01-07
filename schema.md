SELECT * FROM students;



🎯 Learning Outcomes

Understand Rust async database connections

Learn PostgreSQL local schema setup

Handle real-world DB issues (schema, search_path)

Write clean, maintainable Rust backend code



🔌 Connect to Database
\c school_db




CREATE TABLE students (
  id SERIAL PRIMARY KEY,
  student_name VARCHAR(100) NOT NULL,
  parent_name VARCHAR(100) NOT NULL,
  pending_fees INT NOT NULL,
  contact_number VARCHAR(15) NOT NULL,
  created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);




\d students;



INSERT INTO students
(student_name, parent_name, pending_fees, contact_number)
VALUES
('Test Student', 'Test Parent', 5000, '9876543210');



🔹 build_students()

Creates sample data

Can later be replaced by:

CSV reader

REST API input

Blockchain event listener

🔹 insert_students()

Uses prepared statements (performance + safety)

Clean separation of DB logic

Async & non-blocking

🔹 generate_contact_number()

Generates valid 10-digit Indian-style numbers

Uses explicit u64 to avoid overflow