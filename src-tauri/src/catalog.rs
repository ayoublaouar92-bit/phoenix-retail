use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::Manager;
#[derive(Serialize)]
pub struct Product { id:i64, name:String, barcode:String, price_cents:i64, cost_cents:i64, active:bool }
#[derive(Deserialize)]
pub struct ProductInput { id:Option<i64>, name:String, barcode:String, price_cents:i64, cost_cents:i64 }
pub(crate) fn db(app:&tauri::AppHandle)->Result<Connection,String>{
 let dir=app.path().app_data_dir().map_err(|e|e.to_string())?;
 std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
 let conn=Connection::open(dir.join("catalog.sqlite3")).map_err(|e|e.to_string())?;
 conn.busy_timeout(std::time::Duration::from_secs(5)).map_err(|e|e.to_string())?;
 conn.execute_batch("CREATE TABLE IF NOT EXISTS products (id INTEGER PRIMARY KEY, name TEXT NOT NULL, barcode TEXT NOT NULL DEFAULT '', price_cents INTEGER NOT NULL CHECK(price_cents>=0), cost_cents INTEGER NOT NULL CHECK(cost_cents>=0), active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1))); CREATE UNIQUE INDEX IF NOT EXISTS products_barcode ON products(barcode) WHERE barcode <> ''; ").map_err(|e|e.to_string())?;
 Ok(conn)
}
#[tauri::command]
pub fn list_products(app:tauri::AppHandle)->Result<Vec<Product>,String>{let conn=db(&app)?;let mut stmt=conn.prepare("SELECT id,name,barcode,price_cents,cost_cents,active FROM products ORDER BY name COLLATE NOCASE,id").map_err(|e|e.to_string())?;let rows=stmt.query_map([],|r|Ok(Product{id:r.get(0)?,name:r.get(1)?,barcode:r.get(2)?,price_cents:r.get(3)?,cost_cents:r.get(4)?,active:r.get::<_,i64>(5)?!=0})).map_err(|e|e.to_string())?;rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())}
#[tauri::command]
pub fn save_product(app:tauri::AppHandle,input:ProductInput)->Result<(),String>{let name=input.name.trim();let barcode=input.barcode.trim();if name.is_empty()||name.chars().count()>200||barcode.chars().count()>80|| !(0..=99_999_999_999).contains(&input.price_cents)||!(0..=99_999_999_999).contains(&input.cost_cents){return Err("Invalid product details".into())}let conn=db(&app)?;let result=match input.id{Some(id)=>conn.execute("UPDATE products SET name=?1,barcode=?2,price_cents=?3,cost_cents=?4 WHERE id=?5",params![name,barcode,input.price_cents,input.cost_cents,id]),None=>conn.execute("INSERT INTO products(name,barcode,price_cents,cost_cents) VALUES (?1,?2,?3,?4)",params![name,barcode,input.price_cents,input.cost_cents])};let n=result.map_err(|e|e.to_string())?;if n!=1{return Err("Product not found".into())}Ok(())}
#[tauri::command]
pub fn set_product_active(app:tauri::AppHandle,id:i64,active:bool)->Result<(),String>{let conn=db(&app)?;let n=conn.execute("UPDATE products SET active=?1 WHERE id=?2",params![if active{1}else{0},id]).map_err(|e|e.to_string())?;if n!=1{return Err("Product not found".into())}Ok(())}
