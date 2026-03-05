# Rust Stock Market Analysis (DataFusion)

A Rust-based data analytics project that analyzes historical stock market data using Apache DataFusion.  
The project demonstrates how to perform SQL-based analytics on CSV datasets using Rust's high-performance data processing ecosystem.

This project analyzes stock data for:

- Apple (AAPL)
- Tesla (TSLA)
- Nvidia (NVDA)

using DataFusion’s query engine and DataFrame API.

--------------------------------------------------

# Project Features

The project performs the following analytics:

1. Average Closing Price  
Calculates the average closing price for each stock across the entire dataset.

2. Highest Closing Day  
Finds the date when each stock had its highest closing price.

3. Monthly Trend Analysis  
Analyzes average closing prices by month to observe long-term trends.

--------------------------------------------------

# Tech Stack

- Rust
- Apache DataFusion
- Tokio (Async Runtime)
- CSV Data Processing
- SQL Queries inside Rust

This project demonstrates how Rust can be used for high-performance analytical workloads.

--------------------------------------------------

# Project Structure

rust-stock-market-analysis
│
├── src/
│   └── main.rs
│
├── data/                # CSV datasets (ignored in git)
│   ├── AAPL.csv
│   ├── TSLA.csv
│   └── NVDA.csv
│
├── Cargo.toml
├── .gitignore
└── README.md

--------------------------------------------------

# Dataset

The project uses historical stock market data in CSV format.

Required files:

data/AAPL.csv  
data/TSLA.csv  
data/NVDA.csv  

Each CSV should contain columns similar to:

Date,Open,High,Low,Close,Adj Close,Volume

--------------------------------------------------

# How to Run the Project

1. Clone the repository

git clone https://github.com/MuskanDhaka515/rust-stock-market-analysis.git  
cd rust-stock-market-analysis

2. Add the dataset

Create a folder named:

data/

Add the following files:

AAPL.csv  
TSLA.csv  
NVDA.csv  

3. Run the analysis

cargo run

--------------------------------------------------

# Example Output

=== Average Close ===

symbol | avg_close  
-------------------  
TSLA  | 194.34  
NVDA  | 42.57  
AAPL  | 32.62  

=== Highest Close Day ===

symbol | date       | close  
----------------------------  
NVDA  | 2001-09-12  
TSLA  | 2020-02-19  
AAPL  | 2020-02-12  

=== Monthly Trend ===

symbol | month | avg_close  
---------------------------  
AAPL  | 2020-01 | ...  
TSLA  | 2020-02 | ...  
NVDA  | 2001-09 | ...  

--------------------------------------------------

# Why This Project Matters

This project demonstrates:

- Using Rust for data analytics
- Running SQL queries on datasets using DataFusion
- Building high-performance data pipelines
- Combining Rust systems programming with data engineering workflows

--------------------------------------------------

# Future Improvements

Potential extensions for this project:

- Add moving average calculations
- Add visualization with Python or VegaLite
- Process larger datasets (Parquet)
- Integrate real-time financial data APIs
- Build a Rust-based financial analytics dashboard

--------------------------------------------------

# Author

Muskan Dhaka

Master's Student — Data Science  
Rowan University  

GitHub:  
https://github.com/MuskanDhaka515

--------------------------------------------------
