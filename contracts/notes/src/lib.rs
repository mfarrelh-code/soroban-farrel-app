#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec};

// Struktur data yang akan menyimpan expenses
#[contracttype]
#[derive(Clone, Debug)]
pub struct Expense {
    id: u64,
    title: String,
    amount: u64,
    category: String,
}

// Storage key untuk data expenses
const EXPENSE_DATA: Symbol = symbol_short!("EXP_DATA");

#[contract]
pub struct ExpenseContract;

#[contractimpl]
impl ExpenseContract {
    // Fungsi untuk mendapatkan semua expenses
    pub fn get_expenses(env: Env) -> Vec<Expense> {
        // 1. ambil data expenses dari storage
        return env.storage().instance().get(&EXPENSE_DATA).unwrap_or(Vec::new(&env));
    }

    // Fungsi untuk menambahkan expense baru
    pub fn add_expense(env: Env, title: String, amount: u64, category: String) -> String {
        // 1. ambil data expenses dari storage
        let mut expenses: Vec<Expense> = env
            .storage()
            .instance()
            .get(&EXPENSE_DATA)
            .unwrap_or(Vec::new(&env));

        // 2. Buat object expense baru
        let expense = Expense {
            id: env.prng().gen::<u64>(),
            title,
            amount,
            category,
        };

        // 3. tambahkan expense baru ke expenses lama
        expenses.push_back(expense);

        // 4. simpan expenses ke storage
        env.storage().instance().set(&EXPENSE_DATA, &expenses);

        return String::from_str(&env, "Expense successfully added");
    }

    // Fungsi untuk menghapus expense berdasarkan id
    pub fn delete_expense(env: Env, id: u64) -> String {
        // 1. ambil data expenses dari storage
        let mut expenses: Vec<Expense> = env
            .storage()
            .instance()
            .get(&EXPENSE_DATA)
            .unwrap_or(Vec::new(&env));

        // 2. cari index expense yang akan dihapus menggunakan perulangan
        for i in 0..expenses.len() {
            if expenses.get(i).unwrap().id == id {
                expenses.remove(i);

                env.storage().instance().set(&EXPENSE_DATA, &expenses);
                return String::from_str(&env, "Expense successfully deleted");
            }
        }

        return String::from_str(&env, "Expense not found");
    }

    // Fungsi untuk menghitung total pengeluaran
    pub fn get_total(env: Env) -> u64 {
        // 1. ambil data expenses dari storage
        let expenses: Vec<Expense> = env
            .storage()
            .instance()
            .get(&EXPENSE_DATA)
            .unwrap_or(Vec::new(&env));

        // 2. jumlahkan semua amount
        let mut total: u64 = 0;
        for i in 0..expenses.len() {
            total += expenses.get(i).unwrap().amount;
        }

        return total;
    }
}

mod test;
