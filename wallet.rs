pub fn withdraw(balance_cents: i64, amount_requested: i64) -> Result<i64, &'static str> {
    if amount_requested <= 0 || amount_requested > balance_cents {
        return Err("invalid amount");
    }
    let amount_i32 = amount_requested as i32;
    process_ledger_entry(amount_i32);
    Ok(balance_cents - amount_requested)
}
