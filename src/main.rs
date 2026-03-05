use datafusion::error::Result;
use datafusion::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let ctx = SessionContext::new();

    // Register tables in lowercase (DataFusion SQL often resolves identifiers to lowercase)
    ctx.register_csv("aapl", "data/AAPL.csv", CsvReadOptions::new().has_header(true))
        .await?;
    ctx.register_csv("tsla", "data/TSLA.csv", CsvReadOptions::new().has_header(true))
        .await?;
    ctx.register_csv("nvda", "data/NVDA.csv", CsvReadOptions::new().has_header(true))
        .await?;

    // Unified view using correct column names from your CSV headers
    ctx.sql(
        r#"
        CREATE OR REPLACE VIEW stocks AS
        SELECT 'AAPL' AS symbol, "Date", "Open", "High", "Low", "Close" FROM aapl
        UNION ALL
        SELECT 'TSLA' AS symbol, "Date", "Open", "High", "Low", "Close" FROM tsla
        UNION ALL
        SELECT 'NVDA' AS symbol, "Date", "Open", "High", "Low", "Close" FROM nvda
        "#,
    )
    .await?
    .collect()
    .await?;

    // 1) Average closing price per stock
    println!("\n=== Average Close ===");
    ctx.sql(
        r#"
        SELECT symbol, ROUND(AVG("Close"), 2) AS avg_close
        FROM stocks
        GROUP BY symbol
        ORDER BY avg_close DESC
        "#,
    )
    .await?
    .show()
    .await?;

    // 2) Highest Close Day per stock (works even if Volume column is missing)
    println!("\n=== Highest Close Day ===");
    ctx.sql(
        r#"
        SELECT symbol, "Date", "Close"
        FROM (
            SELECT symbol, "Date", "Close",
                   ROW_NUMBER() OVER (PARTITION BY symbol ORDER BY "Close" DESC) AS rn
            FROM stocks
        )
        WHERE rn = 1
        ORDER BY "Close" DESC
        "#,
    )
    .await?
    .show()
    .await?;

    // 3) Monthly average close trend
println!("\n=== Monthly Trend ===");
ctx.sql(
    r#"
    SELECT symbol,
           SUBSTR(CAST("Date" AS VARCHAR), 1, 7) AS month,
           ROUND(AVG("Close"), 2) AS avg_close
    FROM stocks
    GROUP BY symbol, month
    ORDER BY symbol, month
    "#,
)
.await?
.show()
.await?;

    Ok(())
}
