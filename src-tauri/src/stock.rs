use rusqlite::{params, TransactionBehavior};
use serde::{Deserialize, Serialize};
use crate::catalog::db;
fn err(e:rusqlite::Error)->String{e.to_string()}
pub(crate) fn open(app:&tauri::AppHandle)->Result<rusqlite::Connection,String>{
 let c=db(app)?;
 c.execute_batch("PRAGMA foreign_keys=ON; CREATE TABLE IF NOT EXISTS stock_meta(product_id INTEGER PRIMARY KEY REFERENCES products(id), category TEXT NOT NULL, unit TEXT NOT NULL, minimum INTEGER NOT NULL CHECK(minimum>=0)); CREATE TABLE IF NOT EXISTS stock_moves(id INTEGER PRIMARY KEY, product_id INTEGER NOT NULL REFERENCES products(id), lot TEXT NOT NULL, expiry TEXT NOT NULL, delta INTEGER NOT NULL CHECK(delta<>0), reason TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP); CREATE INDEX IF NOT EXISTS stock_moves_product ON stock_moves(product_id,lot,expiry);").map_err(err)?; Ok(c)
}
#[derive(Serialize)] pub struct StockRow{ id:i64,name:String,barcode:String,category:String,unit:String,minimum:i64,quantity:i64 }
#[derive(Serialize)] pub struct Lot{lot:String,expiry:String,quantity:i64}
#[derive(Serialize)] pub struct Movement{id:i64,lot:String,expiry:String,delta:i64,reason:String,created_at:String}
#[derive(Deserialize)] pub struct Meta{product_id:i64,category:String,unit:String,minimum:i64}
#[derive(Deserialize)] pub struct Change{product_id:i64,lot:String,expiry:String,delta:i64,reason:String}
#[tauri::command] pub fn list_stock(app:tauri::AppHandle)->Result<Vec<StockRow>,String>{let c=open(&app)?;let mut s=c.prepare("SELECT p.id,p.name,p.barcode,coalesce(m.category,''),coalesce(m.unit,'piece'),coalesce(m.minimum,0),coalesce((SELECT sum(delta) FROM stock_moves WHERE product_id=p.id),0) FROM products p LEFT JOIN stock_meta m ON m.product_id=p.id WHERE p.active=1 ORDER BY p.name").map_err(err)?;let r=s.query_map([],|r|Ok(StockRow{id:r.get(0)?,name:r.get(1)?,barcode:r.get(2)?,category:r.get(3)?,unit:r.get(4)?,minimum:r.get(5)?,quantity:r.get(6)?})).map_err(err)?;r.collect::<Result<Vec<_>,_>>().map_err(err)}
#[tauri::command] pub fn stock_lots(app:tauri::AppHandle,product_id:i64)->Result<Vec<Lot>,String>{let c=open(&app)?;let mut s=c.prepare("SELECT lot,expiry,sum(delta) FROM stock_moves WHERE product_id=?1 GROUP BY lot,expiry HAVING sum(delta)>0 ORDER BY expiry='' ,expiry,lot").map_err(err)?;let r=s.query_map([product_id],|r|Ok(Lot{lot:r.get(0)?,expiry:r.get(1)?,quantity:r.get(2)?})).map_err(err)?;r.collect::<Result<Vec<_>,_>>().map_err(err)}
#[tauri::command] pub fn stock_history(app:tauri::AppHandle,product_id:i64)->Result<Vec<Movement>,String>{let c=open(&app)?;let mut s=c.prepare("SELECT id,lot,expiry,delta,reason,created_at FROM stock_moves WHERE product_id=?1 ORDER BY id DESC LIMIT 200").map_err(err)?;let r=s.query_map([product_id],|r|Ok(Movement{id:r.get(0)?,lot:r.get(1)?,expiry:r.get(2)?,delta:r.get(3)?,reason:r.get(4)?,created_at:r.get(5)?})).map_err(err)?;r.collect::<Result<Vec<_>,_>>().map_err(err)}
#[tauri::command] pub fn save_stock_meta(app:tauri::AppHandle,input:Meta)->Result<(),String>{
 if !["piece","box","carton","kg","liter"].contains(&input.unit.as_str()) || input.category.chars().count()>100 || !(0..=1_000_000_000).contains(&input.minimum) || (discrete(&input.unit)&&input.minimum%1000!=0){return Err("Invalid stock settings".into())}
 let mut c=open(&app)?;let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
 let (active,unit):(i64,String)=t.query_row("SELECT p.active,coalesce(m.unit,'piece') FROM products p LEFT JOIN stock_meta m ON m.product_id=p.id WHERE p.id=?1",[input.product_id],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;
 if active!=1{return Err("Archived product".into())} let count:i64=t.query_row("SELECT count(*) FROM stock_moves WHERE product_id=?1",[input.product_id],|r|r.get(0)).map_err(err)?;if count>0&&unit!=input.unit{return Err("Unit cannot change after stock movements".into())}
 t.execute("INSERT INTO stock_meta VALUES(?1,?2,?3,?4) ON CONFLICT(product_id) DO UPDATE SET category=excluded.category,unit=excluded.unit,minimum=excluded.minimum",params![input.product_id,input.category.trim(),input.unit,input.minimum]).map_err(err)?;t.commit().map_err(err)
}
fn discrete(unit:&str)->bool{matches!(unit,"piece"|"box"|"carton")}
fn valid_date(s:&str)->bool{if s.is_empty(){return true} let b=s.as_bytes();if b.len()!=10||b[4]!=b'-'||b[7]!=b'-'||b.iter().enumerate().any(|(i,x)|i!=4&&i!=7&&!x.is_ascii_digit()){return false}let y=s[0..4].parse::<u32>().unwrap_or(0);let m=s[5..7].parse::<u32>().unwrap_or(0);let d=s[8..10].parse::<u32>().unwrap_or(0);let max=match m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if y%400==0||(y%4==0&&y%100!=0){29}else{28},_=>0};y>0&&d>0&&d<=max}
#[tauri::command] pub fn change_stock(app:tauri::AppHandle,input:Change)->Result<(),String>{
 let lot=input.lot.trim();let reason=input.reason.trim();if input.delta==0||!(-1_000_000_000..=1_000_000_000).contains(&input.delta)||lot.chars().count()>100||reason.is_empty()||reason.chars().count()>200||!valid_date(&input.expiry)||(!input.expiry.is_empty()&&lot.is_empty()){return Err("Invalid movement; expiry requires a lot number".into())}
 let mut c=open(&app)?;let t=c.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
 let (active,unit):(i64,String)=t.query_row("SELECT p.active,coalesce(m.unit,'piece') FROM products p LEFT JOIN stock_meta m ON m.product_id=p.id WHERE p.id=?1",[input.product_id],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?;if active!=1|| (discrete(&unit)&&input.delta%1000!=0){return Err("Archived product or fractional discrete unit".into())}
 let balance:i64=t.query_row("SELECT coalesce(sum(delta),0) FROM stock_moves WHERE product_id=?1 AND lot=?2 AND expiry=?3",params![input.product_id,lot,input.expiry],|r|r.get(0)).map_err(err)?;let total:i64=t.query_row("SELECT coalesce(sum(delta),0) FROM stock_moves WHERE product_id=?1",[input.product_id],|r|r.get(0)).map_err(err)?;if balance+input.delta<0||total+input.delta>1_000_000_000{return Err("Insufficient lot stock or stock limit exceeded".into())}
 t.execute("INSERT INTO stock_moves(product_id,lot,expiry,delta,reason) VALUES(?1,?2,?3,?4,?5)",params![input.product_id,lot,input.expiry,input.delta,reason]).map_err(err)?;t.commit().map_err(err)
}
#[cfg(test)] mod tests{use super::*;#[test]fn dates(){assert!(valid_date("2028-02-29"));assert!(!valid_date("2027-02-29"));assert!(!valid_date("2026-13-01"));assert!(valid_date(""));}}
