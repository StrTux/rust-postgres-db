use rand::Rng;
use std::env;
use tokio_postgres::{Client, Error, NoTls};

#[tokio::main]
async fn main() -> Result<(), Error> {
    let db_url = get_database_url();

    let (client, connection) = tokio_postgres::connect(&db_url, NoTls).await?;
    println!("✅ PostgreSQL connected");

    // Run connection in background
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("❌ Connection error: {}", e);
        }
    });

    let students = build_students();

    insert_students(&client, &students).await?;

    println!("🎉 All student records inserted successfully");
    Ok(())
}

/* ----------------------------- CONFIG ----------------------------- */

fn get_database_url() -> String {
    env::var("DATABASE_URL").unwrap_or_else(|_| {
        println!("⚠️ DATABASE_URL not found, using local defaults");
        "host=localhost user=postgres dbname=school_db".to_string()
    })
}

/* ----------------------------- MODEL ------------------------------ */

#[derive(Debug)]
struct Student {
    student_name: String,
    parent_name: String,
    pending_fees: i32,
    contact_number: String,
}

/* --------------------------- DATA SET ----------------------------- */

fn build_students() -> Vec<Student> {
    vec![
        Student {
            student_name: "Aarav Mehta".into(),
            parent_name: "Sanjay Mehta".into(),
            pending_fees: 15000,
            contact_number: generate_contact_number(),
        },
        Student {
            student_name: "Ishita Kapoor".into(),
            parent_name: "Rohit Kapoor".into(),
            pending_fees: 6000,
            contact_number: generate_contact_number(),
        },
        Student {
            student_name: "Vivaan Singh".into(),
            parent_name: "Anil Singh".into(),
            pending_fees: 11000,
            contact_number: generate_contact_number(),
        },
        Student {
            student_name: "Ananya Iyer".into(),
            parent_name: "Ramesh Iyer".into(),
            pending_fees: 4000,
            contact_number: generate_contact_number(),
        },
        Student {
            student_name: "Kabir Malhotra".into(),
            parent_name: "Deepak Malhotra".into(),
            pending_fees: 9000,
            contact_number: generate_contact_number(),
        },
    ]
}

/* --------------------------- DATABASE ----------------------------- */

async fn insert_students(client: &Client, students: &[Student]) -> Result<(), Error> {
    let stmt = client
        .prepare(
            "INSERT INTO students
            (student_name, parent_name, pending_fees, contact_number)
            VALUES ($1, $2, $3, $4)",
        )
        .await?;

    for student in students {
        client
            .execute(
                &stmt,
                &[
                    &student.student_name,
                    &student.parent_name,
                    &student.pending_fees,
                    &student.contact_number,
                ],
            )
            .await?;

        println!(
            "📌 Inserted → {} | Parent: {} | Fees: {}",
            student.student_name, student.parent_name, student.pending_fees
        );
    }

    Ok(())
}

/* --------------------------- UTILITIES ---------------------------- */

fn generate_contact_number() -> String {
    let mut rng = rand::thread_rng();
    let number: u64 = rng.gen_range(6_000_000_000..9_999_999_999);
    number.to_string()
}
