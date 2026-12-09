// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, catalog::list_products, catalog::save_product, catalog::set_product_active, stock::list_stock, stock::stock_lots, stock::stock_history, stock::save_stock_meta, stock::change_stock, retail::retail_contacts, retail::retail_save_contact, retail::retail_checkout, retail::retail_sales, retail::retail_expenses, retail::retail_add_expense, retail::retail_summary, business::receive_purchase, business::purchases, business::invoice_lines, business::sales_days, operations::ops_health, operations::ops_backup, operations::ops_export, operations::ops_top_products, operations::ops_expiry, operations::ops_reorder, operations::ops_period, operations::ops_backup_list, operations::ops_backup_verify, operations::ops_cash_days, operations::ops_stock_audit, operations::ops_trading_review, operations::ops_drawers, operations::ops_drawer_open, operations::ops_drawer_event, operations::ops_drawer_close, operations::ops_ledger_contacts, operations::ops_ledger_entries, operations::ops_ledger_add, operations::ops_profile, operations::ops_profile_save, operations::ops_finance_export, operations::ops_count_lots, operations::ops_count_history, operations::ops_count_apply, operations::ops_supplier_prices, operations::ops_integrity_review, operations::ops_margin_review, operations::ops_receive_products, operations::ops_receive_batches, operations::ops_receive_batch, operations::ops_po_create, operations::ops_po_list, operations::ops_po_detail, operations::ops_po_candidates, operations::ops_po_link, operations::ops_po_cancel, operations::ops_return_lines, operations::ops_return_summary, operations::ops_return_cash, operations::ops_inspection_queue, operations::ops_inspection_history, operations::ops_inspection_record, operations::ops_payment_days])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

mod catalog;

mod stock;

mod retail;

mod business;

mod operations;
