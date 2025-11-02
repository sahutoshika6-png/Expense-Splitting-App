#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to track expense details
#[contracttype]
#[derive(Clone)]
pub struct Expense {
    pub expense_id: u64,
    pub description: String,
    pub total_amount: i64,
    pub paid_by: Address,
    pub split_count: u64,
    pub amount_per_person: i64,
    pub is_settled: bool,
}

// Structure to track debt between two users
#[contracttype]
#[derive(Clone)]
pub struct Debt {
    pub debtor: Address,
    pub creditor: Address,
    pub amount: i64,
}

// Mapping expense ID to Expense struct
#[contracttype]
pub enum ExpenseBook {
    Expense(u64)
}

// Counter for expense IDs
const EXPENSE_COUNT: Symbol = symbol_short!("EXP_CNT");

#[contract]
pub struct ExpenseSplitContract;

#[contractimpl]
impl ExpenseSplitContract {

    // Function to create a new expense
    pub fn create_expense(
        env: Env, 
        description: String, 
        total_amount: i64, 
        paid_by: Address,
        split_count: u64
    ) -> u64 {
        // Authenticate the caller
        paid_by.require_auth();

        let mut expense_count: u64 = env.storage().instance().get(&EXPENSE_COUNT).unwrap_or(0);
        expense_count += 1;

        // Calculate amount per person
        let amount_per_person = total_amount / (split_count as i64);

        // Create expense record
        let expense = Expense {
            expense_id: expense_count,
            description,
            total_amount,
            paid_by: paid_by.clone(),
            split_count,
            amount_per_person,
            is_settled: false,
        };

        // Store the expense
        env.storage().instance().set(&ExpenseBook::Expense(expense_count), &expense);
        env.storage().instance().set(&EXPENSE_COUNT, &expense_count);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Expense created with ID: {}", expense_count);
        
        expense_count
    }

    // Function to view an expense by ID
    pub fn view_expense(env: Env, expense_id: u64) -> Expense {
        let key = ExpenseBook::Expense(expense_id);
        
        env.storage().instance().get(&key).unwrap_or(Expense {
            expense_id: 0,
            description: String::from_str(&env, "Not_Found"),
            total_amount: 0,
            paid_by: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            split_count: 0,
            amount_per_person: 0,
            is_settled: false,
        })
    }

    // Function to settle a debt for an expense
    pub fn settle_expense(env: Env, expense_id: u64, debtor: Address) {
        // Authenticate the debtor
        debtor.require_auth();

        let mut expense = Self::view_expense(env.clone(), expense_id);
        
        if expense.expense_id == 0 {
            log!(&env, "Expense not found!");
            panic!("Expense not found!");
        }

        if expense.is_settled {
            log!(&env, "Expense already settled!");
            panic!("Expense already settled!");
        }

        // Mark expense as settled
        expense.is_settled = true;
        
        // Update storage
        env.storage().instance().set(&ExpenseBook::Expense(expense_id), &expense);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Expense {} settled by debtor", expense_id);
    }

    // Function to get total expense count
    pub fn get_expense_count(env: Env) -> u64 {
        env.storage().instance().get(&EXPENSE_COUNT).unwrap_or(0)
    }
}