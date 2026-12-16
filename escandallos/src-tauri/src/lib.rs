mod db;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, Row};
use std::io::Write;
use tauri::Manager;

// ========================================
// MODELOS
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Proveedor {
    pub id: i64,
    pub nombre: String,
    pub contacto: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub notas: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProveedorInput {
    pub nombre: String,
    pub contacto: Option<String>,
    pub telefono: Option<String>,
    pub email: Option<String>,
    pub direccion: Option<String>,
    pub notas: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Ingrediente {
    pub id: i64,
    pub nombre: String,
    pub unidad_base: String,
    pub categoria: Option<String>,
    pub alergenos: Option<String>,
    pub precio: Option<f64>,
    pub proveedor_nombre: Option<String>,
    pub tipo: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct IngredienteInput {
    pub nombre: String,
    pub unidad_base: String,
    pub categoria: Option<String>,
    pub alergenos: Option<String>,
    pub precio: Option<f64>,
    pub tipo: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Receta {
    pub id: i64,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub elaboracion: Option<String>,
    pub conservacion: Option<String>,
    pub regeneracion: Option<String>,
    pub vida_util: Option<String>,
    pub categoria: Option<String>,
    pub porciones: i32,
    pub tiempo_preparacion: Option<i32>,
    pub es_base: bool,
    pub precio_venta: Option<f64>,
    pub precio_venta_entero: Option<f64>,
    pub margen_porcentaje: Option<f64>,
    pub peso_por_racion: Option<f64>,
    pub iva_porcentaje: Option<f64>,
    pub tipo_receta: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RecetaInput {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub elaboracion: Option<String>,
    pub conservacion: Option<String>,
    pub regeneracion: Option<String>,
    pub vida_util: Option<String>,
    pub categoria: Option<String>,
    pub porciones: Option<i32>,
    pub tiempo_preparacion: Option<i32>,
    pub es_base: Option<bool>,
    pub precio_venta: Option<f64>,
    pub precio_venta_entero: Option<f64>,
    pub margen_porcentaje: Option<f64>,
    pub peso_por_racion: Option<f64>,
    pub iva_porcentaje: Option<f64>,
    pub tipo_receta: Option<String>,
}

// ========================================
// PROVEEDORES
// ========================================

#[tauri::command]
async fn get_proveedores() -> Result<Vec<Proveedor>, String> {
    let pool = &db::get_pool();
    let rows: Vec<Proveedor> = sqlx::query_as("SELECT id, nombre, contacto, telefono, email, direccion, notas FROM proveedores ORDER BY nombre")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
async fn create_proveedor(input: ProveedorInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO proveedores (nombre, contacto, telefono, email, direccion, notas) VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind(&input.nombre)
    .bind(&input.contacto)
    .bind(&input.telefono)
    .bind(&input.email)
    .bind(&input.direccion)
    .bind(&input.notas)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_proveedor(id: i64, input: ProveedorInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE proveedores SET nombre = ?, contacto = ?, telefono = ?, email = ?, direccion = ?, notas = ? WHERE id = ?"
    )
    .bind(&input.nombre)
    .bind(&input.contacto)
    .bind(&input.telefono)
    .bind(&input.email)
    .bind(&input.direccion)
    .bind(&input.notas)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_proveedor(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM proveedores WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// INGREDIENTES
// ========================================

#[tauri::command]
async fn get_ingredientes(tipo: Option<String>) -> Result<Vec<Ingrediente>, String> {
    let pool = &db::get_pool();
    let sql = match &tipo {
        Some(t) => "SELECT i.id, i.nombre, i.unidad_base, i.categoria, i.alergenos, CAST(ip.precio_por_unidad_base AS DOUBLE) AS precio, p.nombre AS proveedor_nombre, i.tipo FROM ingredientes i LEFT JOIN ingrediente_precios ip ON i.id = ip.ingrediente_id AND ip.es_predeterminado = 1 LEFT JOIN proveedores p ON ip.proveedor_id = p.id WHERE i.tipo = ? ORDER BY i.nombre",
        None => "SELECT i.id, i.nombre, i.unidad_base, i.categoria, i.alergenos, CAST(ip.precio_por_unidad_base AS DOUBLE) AS precio, p.nombre AS proveedor_nombre, i.tipo FROM ingredientes i LEFT JOIN ingrediente_precios ip ON i.id = ip.ingrediente_id AND ip.es_predeterminado = 1 LEFT JOIN proveedores p ON ip.proveedor_id = p.id ORDER BY i.nombre",
    };
    let mut q = sqlx::query(sql);
    if let Some(t) = &tipo {
        q = q.bind(t);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Ingrediente> = rows.iter().map(|r| {
        Ingrediente {
            id: r.try_get("id").unwrap_or_default(),
            nombre: r.try_get("nombre").unwrap_or_default(),
            unidad_base: r.try_get("unidad_base").unwrap_or_default(),
            categoria: r.try_get("categoria").ok().flatten(),
            alergenos: r.try_get("alergenos").ok().flatten(),
            precio: r.try_get::<f64, _>("precio").ok(),
            proveedor_nombre: r.try_get("proveedor_nombre").ok().flatten(),
            tipo: r.try_get("tipo").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_ingrediente(input: IngredienteInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO ingredientes (nombre, unidad_base, categoria, alergenos, tipo) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&input.nombre)
    .bind(&input.unidad_base)
    .bind(&input.categoria)
    .bind(&input.alergenos)
    .bind(input.tipo.as_deref().unwrap_or("ingrediente"))
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    let ingrediente_id = result.last_insert_id() as i64;

    if let Some(precio) = input.precio {
        if precio > 0.0 {
            let existing: Option<(i64,)> = sqlx::query_as(
                "SELECT id FROM ingrediente_precios WHERE ingrediente_id = ? AND es_predeterminado = 1 LIMIT 1"
            ).bind(ingrediente_id).fetch_optional(pool).await.ok().flatten();
            if let Some((prec_id,)) = existing {
                sqlx::query("UPDATE ingrediente_precios SET precio_por_unidad_base = ? WHERE id = ?")
                    .bind(precio).bind(prec_id).execute(pool).await.ok();
            } else {
                sqlx::query(
                    "INSERT INTO ingrediente_precios (ingrediente_id, proveedor_id, precio, cantidad, unidad, precio_por_unidad_base, es_predeterminado) SELECT ?, id, ?, 1, ?, ?, 1 FROM proveedores LIMIT 1"
                ).bind(ingrediente_id).bind(precio).bind(&input.unidad_base).bind(precio).execute(pool).await.ok();
            }
        }
    }

    Ok(ingrediente_id)
}

#[tauri::command]
async fn update_ingrediente(id: i64, input: IngredienteInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE ingredientes SET nombre = ?, unidad_base = ?, categoria = ?, alergenos = ?, tipo = ? WHERE id = ?"
    )
    .bind(&input.nombre)
    .bind(&input.unidad_base)
    .bind(&input.categoria)
    .bind(&input.alergenos)
    .bind(input.tipo.as_deref().unwrap_or("ingrediente"))
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    if let Some(precio) = input.precio {
        if precio > 0.0 {
            let existing: Option<(i64,)> = sqlx::query_as(
                "SELECT id FROM ingrediente_precios WHERE ingrediente_id = ? AND es_predeterminado = 1 LIMIT 1"
            ).bind(id).fetch_optional(pool).await.ok().flatten();
            if let Some((prec_id,)) = existing {
                sqlx::query("UPDATE ingrediente_precios SET precio_por_unidad_base = ? WHERE id = ?")
                    .bind(precio).bind(prec_id).execute(pool).await.ok();
            } else {
                sqlx::query(
                    "INSERT INTO ingrediente_precios (ingrediente_id, proveedor_id, precio, cantidad, unidad, precio_por_unidad_base, es_predeterminado) SELECT ?, id, ?, 1, ?, ?, 1 FROM proveedores LIMIT 1"
                ).bind(id).bind(precio).bind(&input.unidad_base).bind(precio).execute(pool).await.ok();
            }
        }
    }

    Ok(())
}

#[tauri::command]
async fn delete_ingrediente(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM ingredientes WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// RECETAS
// ========================================

#[tauri::command]
async fn get_recetas() -> Result<Vec<Receta>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT id, nombre, descripcion, elaboracion, conservacion, regeneracion, vida_util, categoria, porciones, tiempo_preparacion, es_base, CAST(precio_venta AS DOUBLE) AS precio_venta, CAST(precio_venta_entero AS DOUBLE) AS precio_venta_entero, CAST(margen_porcentaje AS DOUBLE) AS margen_porcentaje, CAST(peso_por_racion AS DOUBLE) AS peso_por_racion, CAST(iva_porcentaje AS DOUBLE) AS iva_porcentaje, tipo_receta FROM recetas ORDER BY nombre";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Receta> = rows.iter().map(|r| {
        Receta {
            id: r.try_get("id").unwrap_or_default(),
            nombre: r.try_get("nombre").unwrap_or_default(),
            descripcion: r.try_get("descripcion").ok().flatten(),
            elaboracion: r.try_get("elaboracion").ok().flatten(),
            conservacion: r.try_get("conservacion").ok().flatten(),
            regeneracion: r.try_get("regeneracion").ok().flatten(),
            vida_util: r.try_get("vida_util").ok().flatten(),
            categoria: r.try_get("categoria").ok().flatten(),
            porciones: r.try_get("porciones").unwrap_or_default(),
            tiempo_preparacion: r.try_get("tiempo_preparacion").ok().flatten(),
            es_base: r.try_get("es_base").unwrap_or_default(),
            precio_venta: r.try_get::<Option<f64>, _>("precio_venta").ok().flatten(),
            precio_venta_entero: r.try_get::<Option<f64>, _>("precio_venta_entero").ok().flatten(),
            margen_porcentaje: r.try_get::<Option<f64>, _>("margen_porcentaje").ok().flatten(),
            peso_por_racion: r.try_get::<Option<f64>, _>("peso_por_racion").ok().flatten(),
            iva_porcentaje: r.try_get::<Option<f64>, _>("iva_porcentaje").ok().flatten(),
            tipo_receta: r.try_get("tipo_receta").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_receta(input: RecetaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO recetas (nombre, descripcion, elaboracion, conservacion, regeneracion, vida_util, categoria, porciones, tiempo_preparacion, es_base, precio_venta, precio_venta_entero, margen_porcentaje, peso_por_racion, iva_porcentaje, tipo_receta) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&input.nombre)
    .bind(&input.descripcion)
    .bind(&input.elaboracion)
    .bind(&input.conservacion)
    .bind(&input.regeneracion)
    .bind(&input.vida_util)
    .bind(&input.categoria)
    .bind(input.porciones.unwrap_or(1))
    .bind(input.tiempo_preparacion)
    .bind(input.es_base.unwrap_or(false))
    .bind(input.precio_venta)
    .bind(input.precio_venta_entero)
    .bind(input.margen_porcentaje)
    .bind(input.peso_por_racion)
    .bind(input.iva_porcentaje.unwrap_or(10.0))
    .bind(input.tipo_receta.as_deref().unwrap_or("pedido"))
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_receta(id: i64, input: RecetaInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE recetas SET nombre = ?, descripcion = ?, elaboracion = ?, conservacion = ?, regeneracion = ?, vida_util = ?, categoria = ?, porciones = ?, tiempo_preparacion = ?, es_base = ?, precio_venta = ?, precio_venta_entero = ?, margen_porcentaje = ?, peso_por_racion = ?, iva_porcentaje = ?, tipo_receta = ? WHERE id = ?"
    )
    .bind(&input.nombre)
    .bind(&input.descripcion)
    .bind(&input.elaboracion)
    .bind(&input.conservacion)
    .bind(&input.regeneracion)
    .bind(&input.vida_util)
    .bind(&input.categoria)
    .bind(input.porciones.unwrap_or(1))
    .bind(input.tiempo_preparacion)
    .bind(input.es_base.unwrap_or(false))
    .bind(input.precio_venta)
    .bind(input.precio_venta_entero)
    .bind(input.margen_porcentaje)
    .bind(input.peso_por_racion)
    .bind(input.iva_porcentaje.unwrap_or(10.0))
    .bind(input.tipo_receta.as_deref().unwrap_or("pedido"))
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_receta(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM recetas WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct IngredienteRecalculo {
    pub receta_ingrediente_id: i64,
    pub nueva_cantidad: f64,
}

#[tauri::command]
async fn update_receta_completa(receta_id: i64, nuevas_porciones: i32, ingredientes: Vec<IngredienteRecalculo>) -> Result<(), String> {
    let pool = &db::get_pool();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    sqlx::query("UPDATE recetas SET porciones = ? WHERE id = ?")
        .bind(nuevas_porciones)
        .bind(receta_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    for ing in &ingredientes {
        if ing.nueva_cantidad <= 0.0 {
            return Err(format!("Cantidad inválida para ingrediente {}: {}", ing.receta_ingrediente_id, ing.nueva_cantidad));
        }
        let result = sqlx::query("UPDATE receta_ingredientes SET cantidad = ? WHERE id = ? AND receta_id = ?")
            .bind(ing.nueva_cantidad)
            .bind(ing.receta_ingrediente_id)
            .bind(receta_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;
        if result.rows_affected() == 0 {
            eprintln!("WARNING: No se actualizó ingrediente id={} para receta_id={}", ing.receta_ingrediente_id, receta_id);
        }
    }

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// INGREDIENTES DE RECETA
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RecetaIngrediente {
    pub id: i64,
    pub receta_id: i64,
    pub ingrediente_id: Option<i64>,
    pub sub_receta_id: Option<i64>,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: f64,
    pub notas: Option<String>,
    pub orden: i32,
    pub tipo_envase: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RecetaIngredienteConNombre {
    pub id: i64,
    pub receta_id: i64,
    pub ingrediente_id: Option<i64>,
    pub ingrediente_nombre: Option<String>,
    pub sub_receta_id: Option<i64>,
    pub sub_receta_nombre: Option<String>,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: f64,
    pub notas: Option<String>,
    pub orden: Option<i32>,
    pub tipo_envase: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RecetaIngredienteInput {
    pub receta_id: i64,
    pub ingrediente_id: Option<i64>,
    pub sub_receta_id: Option<i64>,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: Option<f64>,
    pub notas: Option<String>,
    pub orden: Option<i32>,
    pub tipo_envase: Option<String>,
}

#[tauri::command]
async fn get_receta_ingredientes(receta_id: i64) -> Result<Vec<RecetaIngredienteConNombre>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT ri.id, ri.receta_id, ri.ingrediente_id, i.nombre AS ingrediente_nombre, ri.sub_receta_id, sr.nombre AS sub_receta_nombre, CAST(ri.cantidad AS DOUBLE) AS cantidad, ri.unidad, CAST(ri.merma_porcentaje AS DOUBLE) AS merma_porcentaje, ri.notas, ri.orden, ri.tipo_envase FROM receta_ingredientes ri LEFT JOIN ingredientes i ON ri.ingrediente_id = i.id LEFT JOIN recetas sr ON ri.sub_receta_id = sr.id WHERE ri.receta_id = ? ORDER BY ri.orden";
    let rows = sqlx::query(sql).bind(receta_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<RecetaIngredienteConNombre> = rows.iter().map(|r| {
        RecetaIngredienteConNombre {
            id: r.try_get("id").unwrap_or_default(),
            receta_id: r.try_get("receta_id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").ok().flatten(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            sub_receta_id: r.try_get("sub_receta_id").ok().flatten(),
            sub_receta_nombre: r.try_get("sub_receta_nombre").ok().flatten(),
            cantidad: r.try_get::<f64, _>("cantidad").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            merma_porcentaje: r.try_get::<f64, _>("merma_porcentaje").unwrap_or(0.0),
            notas: r.try_get("notas").ok().flatten(),
            orden: r.try_get("orden").ok().flatten(),
            tipo_envase: r.try_get("tipo_envase").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn add_receta_ingrediente(input: RecetaIngredienteInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO receta_ingredientes (receta_id, ingrediente_id, sub_receta_id, cantidad, unidad, merma_porcentaje, notas, orden, tipo_envase) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(input.receta_id)
    .bind(input.ingrediente_id)
    .bind(input.sub_receta_id)
    .bind(input.cantidad)
    .bind(&input.unidad)
    .bind(input.merma_porcentaje.unwrap_or(0.0))
    .bind(&input.notas)
    .bind(input.orden.unwrap_or(0))
    .bind(&input.tipo_envase)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    let new_id = result.last_insert_id() as i64;
    Ok(new_id)
}

#[tauri::command]
async fn delete_receta_ingrediente(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM receta_ingredientes WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct RecetaIngredienteUpdateInput {
    pub id: i64,
    pub ingrediente_id: Option<i64>,
    pub sub_receta_id: Option<i64>,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: f64,
    pub notas: Option<String>,
    pub tipo_envase: Option<String>,
}

#[tauri::command]
async fn update_receta_ingrediente(input: RecetaIngredienteUpdateInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE receta_ingredientes SET ingrediente_id = ?, sub_receta_id = ?, cantidad = ?, unidad = ?, merma_porcentaje = ?, notas = ?, tipo_envase = ? WHERE id = ?"
    )
    .bind(input.ingrediente_id)
    .bind(input.sub_receta_id)
    .bind(input.cantidad)
    .bind(&input.unidad)
    .bind(input.merma_porcentaje)
    .bind(&input.notas)
    .bind(&input.tipo_envase)
    .bind(input.id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// RECETAS BASE (es_base = true)
// ========================================

#[tauri::command]
async fn get_recetas_base() -> Result<Vec<Receta>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT id, nombre, descripcion, elaboracion, conservacion, regeneracion, vida_util, categoria, porciones, tiempo_preparacion, es_base, CAST(precio_venta AS DOUBLE) AS precio_venta, CAST(precio_venta_entero AS DOUBLE) AS precio_venta_entero, CAST(margen_porcentaje AS DOUBLE) AS margen_porcentaje, CAST(peso_por_racion AS DOUBLE) AS peso_por_racion, CAST(iva_porcentaje AS DOUBLE) AS iva_porcentaje, tipo_receta FROM recetas WHERE es_base = 1 ORDER BY nombre";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Receta> = rows.iter().map(|r| {
        Receta {
            id: r.try_get("id").unwrap_or_default(),
            nombre: r.try_get("nombre").unwrap_or_default(),
            descripcion: r.try_get("descripcion").ok().flatten(),
            elaboracion: r.try_get("elaboracion").ok().flatten(),
            conservacion: r.try_get("conservacion").ok().flatten(),
            regeneracion: r.try_get("regeneracion").ok().flatten(),
            vida_util: r.try_get("vida_util").ok().flatten(),
            categoria: r.try_get("categoria").ok().flatten(),
            porciones: r.try_get("porciones").unwrap_or_default(),
            tiempo_preparacion: r.try_get("tiempo_preparacion").ok().flatten(),
            es_base: r.try_get("es_base").unwrap_or_default(),
            precio_venta: r.try_get::<Option<f64>, _>("precio_venta").ok().flatten(),
            precio_venta_entero: r.try_get::<Option<f64>, _>("precio_venta_entero").ok().flatten(),
            margen_porcentaje: r.try_get::<Option<f64>, _>("margen_porcentaje").ok().flatten(),
            peso_por_racion: r.try_get::<Option<f64>, _>("peso_por_racion").ok().flatten(),
            iva_porcentaje: r.try_get::<Option<f64>, _>("iva_porcentaje").ok().flatten(),
            tipo_receta: r.try_get("tipo_receta").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

// ========================================
// ALERGENOS DE RECETA
// ========================================

#[tauri::command]
async fn get_receta_alergenos(receta_id: i64) -> Result<Vec<String>, String> {
    let pool = &db::get_pool();
    let rows: Vec<(Option<String>,)> = sqlx::query_as(
        "SELECT DISTINCT i.alergenos FROM receta_ingredientes ri INNER JOIN ingredientes i ON ri.ingrediente_id = i.id WHERE ri.receta_id = ? AND i.alergenos IS NOT NULL AND i.alergenos != '' AND i.alergenos != '[]'"
    )
    .bind(receta_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut alergenos: Vec<String> = Vec::new();
    for row in rows {
        if let Some(json) = &row.0 {
            if let Ok(parsed) = serde_json::from_str::<Vec<String>>(json) {
                for a in parsed {
                    if !alergenos.contains(&a) {
                        alergenos.push(a);
                    }
                }
            }
        }
    }
    alergenos.sort();
    Ok(alergenos)
}

// ========================================
// CALCULO DE COSTES
// ========================================

#[derive(Debug, Serialize, Deserialize)]
pub struct CosteIngrediente {
    pub ingrediente_nombre: String,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: f64,
    pub precio_unitario: Option<f64>,
    pub precio_por_unidad_receta: Option<f64>,
    pub coste: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CosteReceta {
    pub coste_total: f64,
    pub coste_porcion: f64,
    pub precio_venta: Option<f64>,
    pub food_cost_pct: Option<f64>,
    pub margen_porcentaje: Option<f64>,
    pub margen_real_pct: Option<f64>,
    pub precio_venta_sugerido: f64,
    pub ingredientes: Vec<CosteIngrediente>,
    pub iva_porcentaje: f64,
    pub precio_venta_entero: Option<f64>,
    pub base_imponible: Option<f64>,
    pub cuota_iva: Option<f64>,
    pub coste_envase_encargo: f64,
    pub coste_envase_porcion: f64,
}

#[tauri::command]
async fn get_receta_coste(receta_id: i64) -> Result<CosteReceta, String> {
    let pool = &db::get_pool();

    let receta = sqlx::query(
        "SELECT id, nombre, descripcion, elaboracion, conservacion, regeneracion, vida_util, categoria, porciones, tiempo_preparacion, es_base, CAST(precio_venta AS DOUBLE) AS precio_venta, CAST(precio_venta_entero AS DOUBLE) AS precio_venta_entero, CAST(margen_porcentaje AS DOUBLE) AS margen_porcentaje, CAST(peso_por_racion AS DOUBLE) AS peso_por_racion, CAST(iva_porcentaje AS DOUBLE) AS iva_porcentaje, tipo_receta FROM recetas WHERE id = ?"
    )
    .bind(receta_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or("Receta no encontrada".to_string())?;

    let receta = Receta {
        id: receta.try_get("id").unwrap_or_default(),
        nombre: receta.try_get("nombre").unwrap_or_default(),
        descripcion: receta.try_get("descripcion").ok().flatten(),
        elaboracion: receta.try_get("elaboracion").ok().flatten(),
        conservacion: receta.try_get("conservacion").ok().flatten(),
        regeneracion: receta.try_get("regeneracion").ok().flatten(),
        vida_util: receta.try_get("vida_util").ok().flatten(),
        categoria: receta.try_get("categoria").ok().flatten(),
        porciones: receta.try_get("porciones").unwrap_or_default(),
        tiempo_preparacion: receta.try_get("tiempo_preparacion").ok().flatten(),
        es_base: receta.try_get("es_base").unwrap_or_default(),
        precio_venta: receta.try_get::<Option<f64>, _>("precio_venta").ok().flatten(),
        precio_venta_entero: receta.try_get::<Option<f64>, _>("precio_venta_entero").ok().flatten(),
        margen_porcentaje: receta.try_get::<Option<f64>, _>("margen_porcentaje").ok().flatten(),
        peso_por_racion: receta.try_get::<Option<f64>, _>("peso_por_racion").ok().flatten(),
        iva_porcentaje: receta.try_get::<Option<f64>, _>("iva_porcentaje").ok().flatten(),
        tipo_receta: receta.try_get("tipo_receta").ok().flatten(),
    };

    // Fetch ALL receta_ingredientes (regular ingredients + sub-recipes)
    let all_ri_rows = sqlx::query(
        "SELECT ri.id, ri.ingrediente_id, ri.sub_receta_id, CAST(ri.cantidad AS DOUBLE) AS cantidad, ri.unidad, CAST(ri.merma_porcentaje AS DOUBLE) AS merma_porcentaje, ri.tipo_envase FROM receta_ingredientes ri WHERE ri.receta_id = ?"
    )
    .bind(receta_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let all_ri: Vec<(i64, Option<i64>, Option<i64>, f64, String, f64, Option<String>)> = all_ri_rows.iter().map(|r| {
        (
            r.try_get("id").unwrap_or_default(),
            r.try_get("ingrediente_id").ok().flatten(),
            r.try_get("sub_receta_id").ok().flatten(),
            r.try_get::<f64, _>("cantidad").unwrap_or(0.0),
            r.try_get("unidad").unwrap_or_default(),
            r.try_get::<f64, _>("merma_porcentaje").unwrap_or(0.0),
            r.try_get("tipo_envase").ok().flatten(),
        )
    }).collect();

    let mut ingredientes: Vec<CosteIngrediente> = Vec::new();
    let mut coste_total: f64 = 0.0;
    let mut coste_envase_porcion: f64 = 0.0;
    let mut coste_envase_encargo: f64 = 0.0;

    for ri in all_ri {
        let ingrediente_id = ri.1;
        let sub_receta_id = ri.2;
        let cantidad = ri.3;
        let unidad = ri.4;
        let merma = ri.5;
        let tipo_envase = ri.6;

            if let Some(sub_rid) = sub_receta_id {
                // Sub-recipe: primero obtener nombre y porciones
                let sub_info: Option<(String, f64)> = {
                    let sql = "SELECT nombre, CAST(porciones AS DOUBLE) AS porciones FROM recetas WHERE id = ?";
                    let row = sqlx::query(sql).bind(sub_rid).fetch_optional(pool).await.map_err(|e| e.to_string())?;
                    row.map(|r| {
                        (r.try_get::<String, _>("nombre").unwrap_or_default(),
                         r.try_get::<f64, _>("porciones").unwrap_or(0.0))
                    })
                };

                if let Some((sub_nombre, sub_porciones)) = sub_info {
                    // Coste completo de la sub-receta: recursivo (sub-recetas
                    // anidadas) y con conversión a la unidad base de cada
                    // ingrediente (mismo cálculo que el resto de la app)
                    let (sub_total, _, _) = calcular_coste_receta(pool, sub_rid)
                        .await
                        .unwrap_or((0.0, 0.0, 0.0));

                    let prop_coste = if sub_porciones > 0.0 {
                        (cantidad / sub_porciones) * sub_total / (1.0 - merma / 100.0).max(0.01)
                    } else {
                        0.0
                    };
                    // Coste por unidad elegida (ej. €/ud de albóndigas usadas)
                    let precio_por_ud = if cantidad > 0.0 {
                        prop_coste / cantidad
                    } else if sub_porciones > 0.0 {
                        (sub_total / sub_porciones) / (1.0 - merma / 100.0).max(0.01)
                    } else {
                        0.0
                    };

                    coste_total += prop_coste;
                    ingredientes.push(CosteIngrediente {
                        ingrediente_nombre: sub_nombre,
                        cantidad,
                        unidad,
                        merma_porcentaje: merma,
                        precio_unitario: None,
                        precio_por_unidad_receta: Some(precio_por_ud),
                        coste: prop_coste,
                    });
                }
            } else if let Some(iid) = ingrediente_id {
            // Regular ingredient
            let ing_row: Option<(String, String)> = sqlx::query_as("SELECT nombre, unidad_base FROM ingredientes WHERE id = ?")
                .bind(iid).fetch_optional(pool).await.map_err(|e| e.to_string())?;
            let (nombre, unidad_base) = match ing_row {
                Some(r) => (r.0, r.1),
                None => continue,
            };

            let precio_row: Option<f64> = sqlx::query(
                "SELECT CAST(precio_por_unidad_base AS DOUBLE) FROM ingrediente_precios WHERE ingrediente_id = ? AND es_predeterminado = 1 LIMIT 1"
            )
            .bind(iid).fetch_optional(pool).await.map_err(|e| e.to_string())?
            .and_then(|r| r.try_get::<f64, _>(0).ok());

            let precio_unitario = precio_row;

            let cantidad_base = if unidad == unidad_base { cantidad }
            else if (unidad == "kg" && unidad_base == "g") || (unidad == "l" && unidad_base == "ml") { cantidad * 1000.0 }
            else if (unidad == "g" && unidad_base == "kg") || (unidad == "ml" && unidad_base == "l") { cantidad / 1000.0 }
            else { cantidad };

            let coste = if let Some(pu) = precio_unitario {
                cantidad_base * pu / (1.0 - merma / 100.0).max(0.01)
            } else { 0.0 };

            // Separar envases: porción se suma por porción, encargo se suma al total encargo
            match tipo_envase.as_deref() {
                Some("porcion") => coste_envase_porcion += coste,
                Some("encargo") => coste_envase_encargo += coste,
                _ => coste_total += coste,
            }

            let precio_por_unidad_receta = precio_unitario.map(|pu| {
                if (unidad == "kg" && unidad_base == "g") || (unidad == "l" && unidad_base == "ml") { pu * 1000.0 }
                else if (unidad == "g" && unidad_base == "kg") || (unidad == "ml" && unidad_base == "l") { pu / 1000.0 }
                else { pu }
            });

            ingredientes.push(CosteIngrediente {
                ingrediente_nombre: nombre,
                cantidad, unidad, merma_porcentaje: merma,
                precio_unitario, precio_por_unidad_receta, coste,
            });
        }
    }

    let porciones = receta.porciones as f64;
    let coste_porcion = if porciones > 0.0 { coste_total / porciones + coste_envase_porcion } else { coste_total + coste_envase_porcion };

    let iva = receta.iva_porcentaje.unwrap_or(10.0);

    // precio_venta es el precio FINAL (con IVA incluido)
    let (base_imponible, cuota_iva) = if let Some(pv) = receta.precio_venta {
        let bi = pv / (1.0 + iva / 100.0);
        let cuota = pv - bi;
        (Some(bi), Some(cuota))
    } else {
        (None, None)
    };

    // Food cost: sobre base imponible (sin IVA)
    let food_cost_pct = base_imponible.map(|bi| {
        if bi > 0.0 { (coste_porcion / bi) * 100.0 } else { 0.0 }
    });

    // Margen real: sobre base imponible (sin IVA)
    let margen_real_pct = base_imponible.map(|bi| {
        if bi > 0.0 { ((bi - coste_porcion) / bi) * 100.0 } else { 0.0 }
    });

    // Precio sugerido: primero calculamos base imponible necesaria para el margen deseado,
    // luego le sumamos el IVA
    let base_sugerida = if let Some(margen) = receta.margen_porcentaje {
        if margen < 100.0 && margen >= 0.0 {
            coste_porcion / (1.0 - margen / 100.0)
        } else {
            coste_porcion * 2.0
        }
    } else {
        coste_porcion * 2.0
    };
    let precio_venta_sugerido = base_sugerida * (1.0 + iva / 100.0);

    Ok(CosteReceta {
        coste_total,
        coste_porcion,
        precio_venta: receta.precio_venta,
        food_cost_pct,
        margen_porcentaje: receta.margen_porcentaje,
        margen_real_pct,
        precio_venta_sugerido,
        ingredientes,
        iva_porcentaje: iva,
        precio_venta_entero: receta.precio_venta_entero,
        base_imponible,
        cuota_iva,
        coste_envase_encargo,
        coste_envase_porcion,
    })
}

// ========================================
// MENUS
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Menu {
    pub id: i64,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub tipo: Option<String>,
    pub activo: bool,
}

#[derive(Debug, Deserialize)]
pub struct MenuInput {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub tipo: Option<String>,
    pub activo: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct MenuReceta {
    pub id: i64,
    pub menu_id: i64,
    pub receta_id: i64,
    pub receta_nombre: Option<String>,
    pub precio_venta: Option<f64>,
    pub orden: i32,
}

#[derive(Debug, Deserialize)]
pub struct MenuRecetaInput {
    pub menu_id: i64,
    pub receta_id: i64,
    pub precio_venta: Option<f64>,
    pub orden: Option<i32>,
}

#[tauri::command]
async fn get_menus() -> Result<Vec<Menu>, String> {
    let pool = &db::get_pool();
    let rows: Vec<Menu> = sqlx::query_as("SELECT id, nombre, descripcion, tipo, activo FROM menus ORDER BY nombre")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
async fn create_menu(input: MenuInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO menus (nombre, descripcion, tipo, activo) VALUES (?, ?, ?, ?)"
    )
    .bind(&input.nombre)
    .bind(&input.descripcion)
    .bind(&input.tipo)
    .bind(input.activo.unwrap_or(true))
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_menu(id: i64, input: MenuInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE menus SET nombre = ?, descripcion = ?, tipo = ?, activo = ? WHERE id = ?"
    )
    .bind(&input.nombre)
    .bind(&input.descripcion)
    .bind(&input.tipo)
    .bind(input.activo.unwrap_or(true))
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_menu(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM menus WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_menu_recetas(menu_id: i64) -> Result<Vec<MenuReceta>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT mr.id, mr.menu_id, mr.receta_id, r.nombre AS receta_nombre, CAST(mr.precio_venta AS DOUBLE) AS precio_venta, mr.orden FROM menu_recetas mr INNER JOIN recetas r ON mr.receta_id = r.id WHERE mr.menu_id = ? ORDER BY mr.orden";
    let rows = sqlx::query(sql).bind(menu_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<MenuReceta> = rows.iter().map(|r| {
        MenuReceta {
            id: r.try_get("id").unwrap_or_default(),
            menu_id: r.try_get("menu_id").unwrap_or_default(),
            receta_id: r.try_get("receta_id").unwrap_or_default(),
            receta_nombre: r.try_get("receta_nombre").ok().flatten(),
            precio_venta: r.try_get::<Option<f64>, _>("precio_venta").ok().flatten(),
            orden: r.try_get("orden").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn add_menu_receta(input: MenuRecetaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO menu_recetas (menu_id, receta_id, precio_venta, orden) VALUES (?, ?, ?, ?)"
    )
    .bind(input.menu_id)
    .bind(input.receta_id)
    .bind(input.precio_venta)
    .bind(input.orden.unwrap_or(0))
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn delete_menu_receta(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM menu_recetas WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_menu_alergenos(menu_id: i64) -> Result<Vec<String>, String> {
    let pool = &db::get_pool();
    let rows: Vec<(Option<String>,)> = sqlx::query_as(
        "SELECT DISTINCT i.alergenos FROM menu_recetas mr INNER JOIN receta_ingredientes ri ON mr.receta_id = ri.receta_id INNER JOIN ingredientes i ON ri.ingrediente_id = i.id WHERE mr.menu_id = ? AND i.alergenos IS NOT NULL AND i.alergenos != '' AND i.alergenos != '[]'"
    )
    .bind(menu_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut alergenos: Vec<String> = Vec::new();
    for row in rows {
        if let Some(json) = &row.0 {
            if let Ok(parsed) = serde_json::from_str::<Vec<String>>(json) {
                for a in parsed {
                    if !alergenos.contains(&a) {
                        alergenos.push(a);
                    }
                }
            }
        }
    }
    alergenos.sort();
    Ok(alergenos)
}

// ========================================
// ALBARANES
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Albaran {
    pub id: i64,
    pub proveedor_id: i64,
    pub proveedor_nombre: Option<String>,
    pub numero_albaran: Option<String>,
    pub fecha_recepcion: String,
    pub total: Option<f64>,
    pub notas: Option<String>,
    pub procesado: bool,
}

#[derive(Debug, Deserialize)]
pub struct AlbaranInput {
    pub proveedor_id: i64,
    pub numero_albaran: Option<String>,
    pub fecha_recepcion: String,
    pub total: Option<f64>,
    pub notas: Option<String>,
    pub procesado: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AlbaranDetalle {
    pub id: i64,
    pub albaran_id: i64,
    pub ingrediente_id: i64,
    pub ingrediente_nombre: Option<String>,
    pub cantidad: f64,
    pub unidad: String,
    pub precio_unitario: f64,
    pub subtotal: Option<f64>,
    pub precio_anterior: Option<f64>,
    pub iva_porcentaje: f64,
    pub precio_con_iva: bool,
}

#[derive(Debug, Deserialize)]
pub struct AlbaranDetalleInput {
    pub albaran_id: i64,
    pub ingrediente_id: i64,
    pub cantidad: f64,
    pub unidad: String,
    pub precio_unitario: f64,
    pub subtotal: Option<f64>,
    #[serde(default)]
    pub iva_porcentaje: f64,
    #[serde(default)]
    pub precio_con_iva: bool,
}

#[tauri::command]
async fn get_albaranes() -> Result<Vec<Albaran>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT a.id, a.proveedor_id, p.nombre AS proveedor_nombre, a.numero_albaran, DATE_FORMAT(a.fecha_recepcion, '%Y-%m-%d') AS fecha_recepcion, CAST(a.total AS DOUBLE) AS total, a.notas, a.procesado FROM albaranes a LEFT JOIN proveedores p ON a.proveedor_id = p.id ORDER BY a.fecha_recepcion DESC";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Albaran> = rows.iter().map(|r| {
        Albaran {
            id: r.try_get("id").unwrap_or_default(),
            proveedor_id: r.try_get("proveedor_id").unwrap_or_default(),
            proveedor_nombre: r.try_get("proveedor_nombre").ok().flatten(),
            numero_albaran: r.try_get("numero_albaran").ok().flatten(),
            fecha_recepcion: r.try_get("fecha_recepcion").unwrap_or_default(),
            total: r.try_get::<Option<f64>, _>("total").ok().flatten(),
            notas: r.try_get("notas").ok().flatten(),
            procesado: r.try_get("procesado").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn get_albaran(id: i64) -> Result<Albaran, String> {
    let pool = &db::get_pool();
    let row = sqlx::query(
        "SELECT a.id, a.proveedor_id, p.nombre AS proveedor_nombre, a.numero_albaran, DATE_FORMAT(a.fecha_recepcion, '%Y-%m-%d') AS fecha_recepcion, CAST(a.total AS DOUBLE) AS total, a.notas, a.procesado FROM albaranes a INNER JOIN proveedores p ON a.proveedor_id = p.id WHERE a.id = ?"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "Albarán no encontrado".to_string())?;
    let result = Albaran {
        id: row.try_get("id").unwrap_or_default(),
        proveedor_id: row.try_get("proveedor_id").unwrap_or_default(),
        proveedor_nombre: row.try_get("proveedor_nombre").ok().flatten(),
        numero_albaran: row.try_get("numero_albaran").ok().flatten(),
        fecha_recepcion: row.try_get("fecha_recepcion").unwrap_or_default(),
        total: row.try_get::<Option<f64>, _>("total").ok().flatten(),
        notas: row.try_get("notas").ok().flatten(),
        procesado: row.try_get("procesado").unwrap_or_default(),
    };
    Ok(result)
}

#[tauri::command]
async fn create_albaran(input: AlbaranInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO albaranes (proveedor_id, numero_albaran, fecha_recepcion, total, notas, procesado) VALUES (?, ?, ?, ?, ?, ?)"
    )
    .bind(input.proveedor_id)
    .bind(&input.numero_albaran)
    .bind(&input.fecha_recepcion)
    .bind(input.total)
    .bind(&input.notas)
    .bind(input.procesado.unwrap_or(false))
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_albaran(id: i64, input: AlbaranInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE albaranes SET proveedor_id = ?, numero_albaran = ?, fecha_recepcion = ?, total = ?, notas = ?, procesado = ? WHERE id = ?"
    )
    .bind(input.proveedor_id)
    .bind(&input.numero_albaran)
    .bind(&input.fecha_recepcion)
    .bind(input.total)
    .bind(&input.notas)
    .bind(input.procesado.unwrap_or(false))
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_albaran(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM albaranes WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_albaran_detalles(albaran_id: i64) -> Result<Vec<AlbaranDetalle>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT ad.id, ad.albaran_id, ad.ingrediente_id, i.nombre AS ingrediente_nombre, CAST(ad.cantidad AS DOUBLE) AS cantidad, ad.unidad, CAST(ad.precio_unitario AS DOUBLE) AS precio_unitario, CAST(ad.subtotal AS DOUBLE) AS subtotal, CAST(ad.precio_anterior AS DOUBLE) AS precio_anterior, CAST(ad.iva_porcentaje AS DOUBLE) AS iva_porcentaje, ad.precio_con_iva FROM albaranes_detalle ad INNER JOIN ingredientes i ON ad.ingrediente_id = i.id WHERE ad.albaran_id = ? ORDER BY ad.id";
    let rows = sqlx::query(sql).bind(albaran_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<AlbaranDetalle> = rows.iter().map(|r| {
        AlbaranDetalle {
            id: r.try_get("id").unwrap_or_default(),
            albaran_id: r.try_get("albaran_id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            cantidad: r.try_get::<f64, _>("cantidad").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            precio_unitario: r.try_get::<f64, _>("precio_unitario").unwrap_or(0.0),
            subtotal: r.try_get::<Option<f64>, _>("subtotal").ok().flatten(),
            precio_anterior: r.try_get::<Option<f64>, _>("precio_anterior").ok().flatten(),
            iva_porcentaje: r.try_get::<f64, _>("iva_porcentaje").unwrap_or(0.0),
            precio_con_iva: r.try_get("precio_con_iva").unwrap_or(false),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn add_albaran_detalle(input: AlbaranDetalleInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO albaranes_detalle (albaran_id, ingrediente_id, cantidad, unidad, precio_unitario, subtotal, iva_porcentaje, precio_con_iva) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(input.albaran_id)
    .bind(input.ingrediente_id)
    .bind(input.cantidad)
    .bind(&input.unidad)
    .bind(input.precio_unitario)
    .bind(input.subtotal)
    .bind(input.iva_porcentaje)
    .bind(input.precio_con_iva)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn delete_albaran_detalle(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM albaranes_detalle WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn convertir_unidad(cantidad: f64, desde: &str, hacia: &str) -> f64 {
    if (desde == "kg" && hacia == "g") || (desde == "l" && hacia == "ml") {
        cantidad * 1000.0
    } else if (desde == "g" && hacia == "kg") || (desde == "ml" && hacia == "l") {
        cantidad / 1000.0
    } else {
        cantidad
    }
}

async fn aplicar_movimiento_stock(
    tx: &mut sqlx::Transaction<'_, sqlx::MySql>,
    ingrediente_id: i64,
    unidad_origen: &str,
    cantidad: f64,
    restar: bool,
    referencia: &str,
    receta_id: Option<i64>,
    notas: &str,
) -> Result<(), String> {
    let inv: Option<(i64, String)> = sqlx::query_as("SELECT id, unidad FROM inventario WHERE ingrediente_id = ?")
        .bind(ingrediente_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| e.to_string())?;

    let (inv_id, unidad_destino) = match inv {
        Some((id, u)) => (id, u),
        None => {
            let ub: Option<String> = sqlx::query_scalar("SELECT unidad_base FROM ingredientes WHERE id = ?")
                .bind(ingrediente_id)
                .fetch_one(&mut **tx)
                .await
                .map_err(|e| e.to_string())?;
            let ub = ub.unwrap_or_else(|| "ud".to_string());
            let res = sqlx::query("INSERT INTO inventario (ingrediente_id, stock_actual, stock_minimo, unidad) VALUES (?, 0, 0, ?)")
                .bind(ingrediente_id)
                .bind(&ub)
                .execute(&mut **tx)
                .await
                .map_err(|e| e.to_string())?;
            (res.last_insert_id() as i64, ub)
        }
    };

    let cantidad_destino = convertir_unidad(cantidad, unidad_origen, &unidad_destino);
    let delta = if restar { -cantidad_destino } else { cantidad_destino };

    sqlx::query("UPDATE inventario SET stock_actual = stock_actual + ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(delta)
        .bind(inv_id)
        .execute(&mut **tx)
        .await
        .map_err(|e| e.to_string())?;

    let tipo = if restar { "salida" } else { "ajuste" };
    sqlx::query("INSERT INTO inventario_movimientos (ingrediente_id, tipo, cantidad, referencia, receta_id, notas) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(ingrediente_id)
        .bind(tipo)
        .bind(cantidad_destino)
        .bind(referencia)
        .bind(receta_id)
        .bind(notas)
        .execute(&mut **tx)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn procesar_albaran(albaran_id: i64) -> Result<(), String> {
    let pool = &db::get_pool();

    let (proveedor_id, procesado, fecha_recepcion): (i64, bool, String) = sqlx::query_as(
        "SELECT proveedor_id, COALESCE(procesado, 0), DATE_FORMAT(fecha_recepcion, '%Y-%m-%d') FROM albaranes WHERE id = ?",
    )
    .bind(albaran_id)
    .fetch_one(pool)
    .await
    .map_err(|e| e.to_string())?;

    if procesado {
        return Ok(());
    }

    let detalles_rows = sqlx::query(
        "SELECT ad.id, ad.albaran_id, ad.ingrediente_id, i.nombre AS ingrediente_nombre, CAST(ad.cantidad AS DOUBLE) AS cantidad, ad.unidad, CAST(ad.precio_unitario AS DOUBLE) AS precio_unitario, CAST(ad.subtotal AS DOUBLE) AS subtotal, CAST(ad.precio_anterior AS DOUBLE) AS precio_anterior, CAST(ad.iva_porcentaje AS DOUBLE) AS iva_porcentaje, ad.precio_con_iva FROM albaranes_detalle ad INNER JOIN ingredientes i ON ad.ingrediente_id = i.id WHERE ad.albaran_id = ?"
    )
    .bind(albaran_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let detalles: Vec<AlbaranDetalle> = detalles_rows.iter().map(|r| {
        AlbaranDetalle {
            id: r.try_get("id").unwrap_or_default(),
            albaran_id: r.try_get("albaran_id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            cantidad: r.try_get::<f64, _>("cantidad").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            precio_unitario: r.try_get::<f64, _>("precio_unitario").unwrap_or(0.0),
            subtotal: r.try_get::<Option<f64>, _>("subtotal").ok().flatten(),
            precio_anterior: r.try_get::<Option<f64>, _>("precio_anterior").ok().flatten(),
            iva_porcentaje: r.try_get::<f64, _>("iva_porcentaje").unwrap_or(0.0),
            precio_con_iva: r.try_get("precio_con_iva").unwrap_or(false),
        }
    }).collect();

    for detalle in &detalles {
        // Update price
        // El coste grabado es lo que se paga de verdad: INCLUYE el IVA.
        // Sin marcar → el importe es la base y se le suma el IVA de su tasa;
        // marcado "con IVA" → el importe introducido ya es el pago completo.
        let precio_coste = if detalle.iva_porcentaje > 0.0 && !detalle.precio_con_iva {
            detalle.precio_unitario * (1.0 + detalle.iva_porcentaje / 100.0)
        } else {
            detalle.precio_unitario
        };

        // Precio por PROVEEDOR: se actualiza (o crea) la fila del proveedor de
        // este albarán y pasa a ser la predeterminada — lo último comprado es
        // el precio activo de los escandallos. Se conservan los precios de los
        // demás proveedores para poder compararlos.
        sqlx::query("UPDATE ingrediente_precios SET es_predeterminado = 0 WHERE ingrediente_id = ?")
            .bind(detalle.ingrediente_id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;

        let fila_proveedor: Option<(i64,)> = sqlx::query_as(
            "SELECT id FROM ingrediente_precios WHERE ingrediente_id = ? AND proveedor_id = ? LIMIT 1"
        )
        .bind(detalle.ingrediente_id)
        .bind(proveedor_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

        if let Some((id,)) = fila_proveedor {
            sqlx::query(
                "UPDATE ingrediente_precios SET precio = ?, precio_por_unidad_base = ?, unidad = ?, es_predeterminado = 1, fecha_actualizacion = CURRENT_TIMESTAMP WHERE id = ?"
            )
            .bind(precio_coste)
            .bind(precio_coste)
            .bind(&detalle.unidad)
            .bind(id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
        } else {
            sqlx::query(
                "INSERT INTO ingrediente_precios (ingrediente_id, proveedor_id, precio, cantidad, unidad, precio_por_unidad_base, es_predeterminado) VALUES (?, ?, ?, 1, ?, ?, 1)"
            )
            .bind(detalle.ingrediente_id)
            .bind(proveedor_id)
            .bind(precio_coste)
            .bind(&detalle.unidad)
            .bind(precio_coste)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
        }

        // Update inventory stock
        let unidad_base: Option<String> = sqlx::query_scalar("SELECT unidad_base FROM ingredientes WHERE id = ?")
            .bind(detalle.ingrediente_id)
            .fetch_one(pool)
            .await
            .map_err(|e| e.to_string())?;

        // Convert quantity to base unit
        let cantidad_base = if let Some(ref ub) = unidad_base {
            if (detalle.unidad == "kg" && ub == "g") || (detalle.unidad == "l" && ub == "ml") {
                detalle.cantidad * 1000.0
            } else if (detalle.unidad == "g" && ub == "kg") || (detalle.unidad == "ml" && ub == "l") {
                detalle.cantidad / 1000.0
            } else {
                detalle.cantidad
            }
        } else {
            detalle.cantidad
        };

        // Upsert inventory
        let existing_inv: Option<(i64,)> = sqlx::query_as("SELECT id FROM inventario WHERE ingrediente_id = ?")
            .bind(detalle.ingrediente_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;

        if let Some((inv_id,)) = existing_inv {
            sqlx::query("UPDATE inventario SET stock_actual = stock_actual + ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE id = ?")
                .bind(cantidad_base)
                .bind(inv_id)
                .execute(pool)
                .await
                .map_err(|e| e.to_string())?;
        } else {
            sqlx::query("INSERT INTO inventario (ingrediente_id, stock_actual, stock_minimo, unidad) VALUES (?, ?, 0, ?)")
                .bind(detalle.ingrediente_id)
                .bind(cantidad_base)
                .bind(unidad_base.as_deref().unwrap_or("ud"))
                .execute(pool)
                .await
                .map_err(|e| e.to_string())?;
        }

        // Record movement
        sqlx::query("INSERT INTO inventario_movimientos (ingrediente_id, tipo, cantidad, referencia, albaran_id, notas) VALUES (?, 'entrada', ?, ?, ?, 'Entrada por albarán')")
            .bind(detalle.ingrediente_id)
            .bind(cantidad_base)
            .bind(format!("Albarán #{}", albaran_id))
            .bind(albaran_id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;

        // Crear lote de trazabilidad para este producto
        let prefix = format!("L-{}-", fecha_recepcion.replace('-', ""));
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lotes_ingredientes WHERE numero_lote LIKE ?")
            .bind(format!("{}%", prefix))
            .fetch_one(pool)
            .await
            .map_err(|e| e.to_string())?;
        let numero_lote = format!("{}{:03}", prefix, count + 1);
        sqlx::query("INSERT INTO lotes_ingredientes (ingrediente_id, proveedor_id, numero_lote, fecha_recepcion, cantidad_recibida, unidad, albaran_id) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(detalle.ingrediente_id)
            .bind(proveedor_id)
            .bind(&numero_lote)
            .bind(&fecha_recepcion)
            .bind(detalle.cantidad)
            .bind(&detalle.unidad)
            .bind(albaran_id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
    }

    sqlx::query("UPDATE albaranes SET procesado = 1 WHERE id = ?")
        .bind(albaran_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;

    Ok(())
}

// ========================================
// LECTURA DE DOCUMENTOS (OCR / PDF)
// ========================================

struct CandidatoOcr {
    programa: std::path::PathBuf,
    ld_library_path: Option<String>,
}

fn rutas_tesseract(app: &tauri::AppHandle) -> Vec<std::path::PathBuf> {
    let mut rutas = Vec::new();
    if let Ok(res) = app.path().resource_dir() {
        rutas.push(res.join("bin").join("tesseract"));
        rutas.push(res.join("tesseract"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            rutas.push(dir.join("bin").join("tesseract"));
            rutas.push(dir.join("tesseract"));
        }
    }
    // Origen de código: tessdata empaquetado y runtime nativo de desarrollo
    if let Some(manifest) = option_env!("CARGO_MANIFEST_DIR") {
        let base = std::path::PathBuf::from(manifest).join("bin");
        rutas.push(base.join("tesseract"));
        rutas.push(base.join("tesseract-linux"));
    }
    rutas
}

fn candidatos_ocr(app: &tauri::AppHandle) -> Vec<CandidatoOcr> {
    let rutas = rutas_tesseract(app);
    let mut out: Vec<CandidatoOcr> = Vec::new();

    if cfg!(windows) {
        for r in &rutas {
            let exe = r.join("tesseract.exe");
            if exe.exists() {
                out.push(CandidatoOcr { programa: exe, ld_library_path: None });
            }
        }
        out.push(CandidatoOcr {
            programa: std::path::PathBuf::from("tesseract"),
            ld_library_path: None,
        });
    } else {
        // Tesseract del sistema (apt install tesseract-ocr ...)
        out.push(CandidatoOcr {
            programa: std::path::PathBuf::from("tesseract"),
            ld_library_path: None,
        });
        // Runtime empaquetado (desarrollo sin instalar nada)
        for r in &rutas {
            let bin = r.join("usr").join("bin").join("tesseract");
            if bin.exists() {
                let lib = r.join("usr").join("lib").join("x86_64-linux-gnu");
                let previo = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
                let ld = if previo.is_empty() {
                    lib.to_string_lossy().to_string()
                } else {
                    format!("{}:{}", lib.to_string_lossy(), previo)
                };
                out.push(CandidatoOcr { programa: bin, ld_library_path: Some(ld) });
                break;
            }
        }
    }
    out
}

fn tessdata_dir(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    rutas_tesseract(app)
        .into_iter()
        .map(|r| r.join("tessdata"))
        .find(|t| t.join("spa.traineddata").exists() || t.join("eng.traineddata").exists())
}

#[tauri::command]
async fn leer_documento_albaran(app: tauri::AppHandle, path: String) -> Result<String, String> {
    let ext = std::path::Path::new(&path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "pdf" => {
            let p = path.clone();
            let texto = tokio::task::spawn_blocking(move || pdf_extract::extract_text(&p))
                .await
                .map_err(|e| e.to_string())?
                .map_err(|e| format!("No se pudo extraer el texto del PDF (¿está escaneado/sin texto?): {}", e))?;
            Ok(texto)
        }
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tif" | "tiff" => {
            let candidatos = candidatos_ocr(&app);
            if candidatos.is_empty() {
                return Err("No se encontró el motor de OCR.".into());
            }

            let mut intentos_tess: Vec<std::path::PathBuf> = Vec::new();
            if let Some(td) = tessdata_dir(&app) {
                intentos_tess.push(td.clone());
                if let Some(p) = td.parent() {
                    intentos_tess.push(p.to_path_buf());
                }
            }
            intentos_tess.push(std::path::PathBuf::new()); // sin --tessdata-dir

            let p = path.clone();
            let candidatos: Vec<(String, Option<String>, std::path::PathBuf)> = candidatos
                .into_iter()
                .map(|c| {
                    (
                        c.programa.to_string_lossy().to_string(),
                        c.ld_library_path,
                        c.programa,
                    )
                })
                .collect();

            let resultado = tokio::task::spawn_blocking(move || {
                let mut ultimo_error = String::new();
                for cand in &candidatos {
                    for tdir in &intentos_tess {
                        let mut cmd = std::process::Command::new(&cand.2);
                        cmd.args([&p, "stdout", "-l", "spa+eng", "--psm", "6"]);
                        if !tdir.as_os_str().is_empty() {
                            cmd.arg("--tessdata-dir").arg(tdir);
                        }
                        if let Some(ld) = &cand.1 {
                            cmd.env("LD_LIBRARY_PATH", ld);
                        }
                        match cmd.output() {
                            Ok(o) if o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty() => {
                                return Ok(String::from_utf8_lossy(&o.stdout).to_string());
                            }
                            Ok(o) => {
                                let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
                                if !err.is_empty() {
                                    ultimo_error = err;
                                }
                            }
                            Err(e) => {
                                ultimo_error = format!("{}: {}", cand.0, e);
                            }
                        }
                    }
                }
                if !ultimo_error.is_empty() {
                    let pista = if !cfg!(windows) {
                        "\n\nSi no tienes tesseract instalado: sudo apt install tesseract-ocr tesseract-ocr-spa"
                    } else {
                        ""
                    };
                    Err(format!("No se pudo ejecutar el OCR. Último error: {}{}", ultimo_error, pista))
                } else {
                    Ok(String::new())
                }
            })
            .await
            .map_err(|e| e.to_string())?;

            resultado
        }
        _ => Err("Formato no soportado. Usa PNG, JPG, WEBP, BMP, TIFF o PDF.".into()),
    }
}

// ========================================
// INVENTARIO
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Inventario {
    pub id: i64,
    pub ingrediente_id: i64,
    pub ingrediente_nombre: Option<String>,
    pub unidad_base: Option<String>,
    pub stock_actual: f64,
    pub stock_minimo: f64,
    pub unidad: String,
    pub ubicacion: Option<String>,
    pub tipo: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InventarioInput {
    pub ingrediente_id: i64,
    pub stock_actual: f64,
    pub stock_minimo: f64,
    pub unidad: String,
    pub ubicacion: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct InventarioMovimiento {
    pub id: i64,
    pub ingrediente_id: i64,
    pub ingrediente_nombre: Option<String>,
    pub tipo: String,
    pub cantidad: f64,
    pub referencia: Option<String>,
    pub albaran_id: Option<i64>,
    pub receta_id: Option<i64>,
    pub notas: Option<String>,
    pub fecha: String,
}

#[derive(Debug, Deserialize)]
pub struct InventarioMovimientoInput {
    pub ingrediente_id: i64,
    pub tipo: String,
    pub cantidad: f64,
    pub referencia: Option<String>,
    pub albaran_id: Option<i64>,
    pub receta_id: Option<i64>,
    pub notas: Option<String>,
}

#[tauri::command]
async fn get_inventario() -> Result<Vec<Inventario>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT inv.id, inv.ingrediente_id, i.nombre AS ingrediente_nombre, i.unidad_base, CAST(inv.stock_actual AS DOUBLE) AS stock_actual, CAST(inv.stock_minimo AS DOUBLE) AS stock_minimo, inv.unidad, inv.ubicacion, i.tipo FROM inventario inv INNER JOIN ingredientes i ON inv.ingrediente_id = i.id ORDER BY i.nombre";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Inventario> = rows.iter().map(|r| {
        Inventario {
            id: r.try_get("id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            unidad_base: r.try_get("unidad_base").ok().flatten(),
            stock_actual: r.try_get::<f64, _>("stock_actual").unwrap_or(0.0),
            stock_minimo: r.try_get::<f64, _>("stock_minimo").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            ubicacion: r.try_get("ubicacion").ok().flatten(),
            tipo: r.try_get("tipo").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn upsert_inventario(input: InventarioInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let existing: Option<(i64,)> = sqlx::query_as("SELECT id FROM inventario WHERE ingrediente_id = ?")
        .bind(input.ingrediente_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

    if let Some((id,)) = existing {
        sqlx::query("UPDATE inventario SET stock_actual = ?, stock_minimo = ?, unidad = ?, ubicacion = ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE id = ?")
            .bind(input.stock_actual)
            .bind(input.stock_minimo)
            .bind(&input.unidad)
            .bind(&input.ubicacion)
            .bind(id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
        Ok(id)
    } else {
        let result = sqlx::query("INSERT INTO inventario (ingrediente_id, stock_actual, stock_minimo, unidad, ubicacion) VALUES (?, ?, ?, ?, ?)")
            .bind(input.ingrediente_id)
            .bind(input.stock_actual)
            .bind(input.stock_minimo)
            .bind(&input.unidad)
            .bind(&input.ubicacion)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.last_insert_id() as i64)
    }
}

#[tauri::command]
async fn delete_inventario(ingrediente_id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM inventario WHERE ingrediente_id = ?")
        .bind(ingrediente_id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_inventario_movimientos(ingrediente_id: Option<i64>) -> Result<Vec<InventarioMovimiento>, String> {
    let pool = &db::get_pool();
    let sql_with = "SELECT m.id, m.ingrediente_id, i.nombre AS ingrediente_nombre, m.tipo, CAST(m.cantidad AS DOUBLE) AS cantidad, m.referencia, m.albaran_id, m.receta_id, m.notas, DATE_FORMAT(m.fecha, '%Y-%m-%d %H:%i') AS fecha FROM inventario_movimientos m INNER JOIN ingredientes i ON m.ingrediente_id = i.id WHERE m.ingrediente_id = ? ORDER BY m.fecha DESC";
    let sql_all = "SELECT m.id, m.ingrediente_id, i.nombre AS ingrediente_nombre, m.tipo, CAST(m.cantidad AS DOUBLE) AS cantidad, m.referencia, m.albaran_id, m.receta_id, m.notas, DATE_FORMAT(m.fecha, '%Y-%m-%d %H:%i') AS fecha FROM inventario_movimientos m INNER JOIN ingredientes i ON m.ingrediente_id = i.id ORDER BY m.fecha DESC LIMIT 100";
    let rows = if let Some(iid) = ingrediente_id {
        sqlx::query(sql_with).bind(iid).fetch_all(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query(sql_all).fetch_all(pool).await.map_err(|e| e.to_string())?
    };
    let result: Vec<InventarioMovimiento> = rows.iter().map(|r| {
        InventarioMovimiento {
            id: r.try_get("id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            tipo: r.try_get("tipo").unwrap_or_default(),
            cantidad: r.try_get::<f64, _>("cantidad").unwrap_or(0.0),
            referencia: r.try_get("referencia").ok().flatten(),
            albaran_id: r.try_get("albaran_id").ok().flatten(),
            receta_id: r.try_get("receta_id").ok().flatten(),
            notas: r.try_get("notas").ok().flatten(),
            fecha: r.try_get("fecha").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn add_inventario_movimiento(input: InventarioMovimientoInput) -> Result<i64, String> {
    let pool = &db::get_pool();

    // Insert movement
    let result = sqlx::query(
        "INSERT INTO inventario_movimientos (ingrediente_id, tipo, cantidad, referencia, albaran_id, receta_id, notas) VALUES (?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(input.ingrediente_id)
    .bind(&input.tipo)
    .bind(input.cantidad)
    .bind(&input.referencia)
    .bind(input.albaran_id)
    .bind(input.receta_id)
    .bind(&input.notas)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    // Update stock
    let delta = match input.tipo.as_str() {
        "entrada" => input.cantidad,
        "salida" | "merma" => -input.cantidad,
        "ajuste" => input.cantidad, // For ajuste, cantidad is the new absolute value
        _ => 0.0,
    };

    if input.tipo == "ajuste" {
        sqlx::query("UPDATE inventario SET stock_actual = ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE ingrediente_id = ?")
            .bind(input.cantidad)
            .bind(input.ingrediente_id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
    } else {
        sqlx::query("UPDATE inventario SET stock_actual = stock_actual + ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE ingrediente_id = ?")
            .bind(delta)
            .bind(input.ingrediente_id)
            .execute(pool)
            .await
            .map_err(|e| e.to_string())?;
    }

    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn delete_inventario_movimiento(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM inventario_movimientos WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// GUARNICIONES
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Guarnicion {
    pub id: i64,
    pub nombre: String,
    pub descripcion: Option<String>,
    pub porciones: i64,
    pub margen_porcentaje: f64,
    pub precio_venta: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct GuarnicionInput {
    pub nombre: String,
    pub descripcion: Option<String>,
    pub porciones: Option<i64>,
    pub margen_porcentaje: Option<f64>,
    pub precio_venta: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct GuarnicionIngrediente {
    pub id: i64,
    pub guarnicion_id: i64,
    pub ingrediente_id: i64,
    pub ingrediente_nombre: Option<String>,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: f64,
}

#[derive(Debug, Deserialize)]
pub struct GuarnicionIngredienteInput {
    pub guarnicion_id: i64,
    pub ingrediente_id: i64,
    pub cantidad: f64,
    pub unidad: String,
    pub merma_porcentaje: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RecetaGuarnicion {
    pub id: i64,
    pub receta_id: i64,
    pub guarnicion_id: i64,
    pub guarnicion_nombre: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RecetaGuarnicionInput {
    pub receta_id: i64,
    pub guarnicion_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CosteGuarnicion {
    pub nombre: String,
    pub coste_total: f64,
    pub porciones: i64,
    pub coste_porcion: f64,
    pub margen_porcentaje: f64,
    pub precio_venta: Option<f64>,
    pub precio_venta_sugerido: f64,
    pub ingredientes: Vec<CosteIngrediente>,
}

// CRUD Guarniciones
#[tauri::command]
async fn get_guarniciones() -> Result<Vec<Guarnicion>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT id, nombre, descripcion, porciones, CAST(margen_porcentaje AS DOUBLE) AS margen_porcentaje, CAST(precio_venta AS DOUBLE) AS precio_venta FROM guarniciones ORDER BY nombre";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Guarnicion> = rows.iter().map(|r| {
        Guarnicion {
            id: r.try_get("id").unwrap_or_default(),
            nombre: r.try_get("nombre").unwrap_or_default(),
            descripcion: r.try_get("descripcion").ok().flatten(),
            porciones: r.try_get("porciones").unwrap_or_default(),
            margen_porcentaje: r.try_get::<f64, _>("margen_porcentaje").unwrap_or(0.0),
            precio_venta: r.try_get::<Option<f64>, _>("precio_venta").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_guarnicion(input: GuarnicionInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query("INSERT INTO guarniciones (nombre, descripcion, porciones, margen_porcentaje, precio_venta) VALUES (?, ?, ?, ?, ?)")
        .bind(&input.nombre).bind(&input.descripcion).bind(input.porciones.unwrap_or(1)).bind(input.margen_porcentaje.unwrap_or(30.0)).bind(input.precio_venta)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_guarnicion(id: i64, input: GuarnicionInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("UPDATE guarniciones SET nombre = ?, descripcion = ?, porciones = ?, margen_porcentaje = ?, precio_venta = ? WHERE id = ?")
        .bind(&input.nombre).bind(&input.descripcion).bind(input.porciones.unwrap_or(1)).bind(input.margen_porcentaje.unwrap_or(30.0)).bind(input.precio_venta).bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_guarnicion(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM guarniciones WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// CRUD Guarnicion Ingredientes
#[tauri::command]
async fn get_guarnicion_ingredientes(guarnicion_id: i64) -> Result<Vec<GuarnicionIngrediente>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT gi.id, gi.guarnicion_id, gi.ingrediente_id, i.nombre AS ingrediente_nombre, CAST(gi.cantidad AS DOUBLE) AS cantidad, gi.unidad, CAST(gi.merma_porcentaje AS DOUBLE) AS merma_porcentaje FROM guarnicion_ingredientes gi INNER JOIN ingredientes i ON gi.ingrediente_id = i.id WHERE gi.guarnicion_id = ? ORDER BY gi.id";
    let rows = sqlx::query(sql).bind(guarnicion_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<GuarnicionIngrediente> = rows.iter().map(|r| {
        GuarnicionIngrediente {
            id: r.try_get("id").unwrap_or_default(),
            guarnicion_id: r.try_get("guarnicion_id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            cantidad: r.try_get::<f64, _>("cantidad").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            merma_porcentaje: r.try_get::<f64, _>("merma_porcentaje").unwrap_or(0.0),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn add_guarnicion_ingrediente(input: GuarnicionIngredienteInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query("INSERT INTO guarnicion_ingredientes (guarnicion_id, ingrediente_id, cantidad, unidad, merma_porcentaje) VALUES (?, ?, ?, ?, ?)")
        .bind(input.guarnicion_id).bind(input.ingrediente_id).bind(input.cantidad)
        .bind(&input.unidad).bind(input.merma_porcentaje.unwrap_or(0.0))
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn delete_guarnicion_ingrediente(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM guarnicion_ingredientes WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// CRUD Receta-Guarnicion
#[tauri::command]
async fn get_receta_guarniciones(receta_id: i64) -> Result<Vec<RecetaGuarnicion>, String> {
    let pool = &db::get_pool();
    let rows: Vec<RecetaGuarnicion> = sqlx::query_as(
        "SELECT rg.id, rg.receta_id, rg.guarnicion_id, g.nombre AS guarnicion_nombre FROM receta_guarniciones rg INNER JOIN guarniciones g ON rg.guarnicion_id = g.id WHERE rg.receta_id = ? ORDER BY g.nombre"
    ).bind(receta_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
async fn add_receta_guarnicion(input: RecetaGuarnicionInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query("INSERT INTO receta_guarniciones (receta_id, guarnicion_id) VALUES (?, ?)")
        .bind(input.receta_id).bind(input.guarnicion_id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn delete_receta_guarnicion(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM receta_guarniciones WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// Coste de guarnicion
#[tauri::command]
async fn get_guarnicion_coste(guarnicion_id: i64) -> Result<CosteGuarnicion, String> {
    let pool = &db::get_pool();
    let guarnicion: Guarnicion = {
        let sql = "SELECT id, nombre, descripcion, porciones, CAST(margen_porcentaje AS DOUBLE) AS margen_porcentaje, CAST(precio_venta AS DOUBLE) AS precio_venta FROM guarniciones WHERE id = ?";
        let row = sqlx::query(sql).bind(guarnicion_id).fetch_optional(pool).await.map_err(|e| e.to_string())?
            .ok_or("Guarnición no encontrada".to_string())?;
        Guarnicion {
            id: row.try_get("id").unwrap_or_default(),
            nombre: row.try_get("nombre").unwrap_or_default(),
            descripcion: row.try_get("descripcion").ok().flatten(),
            porciones: row.try_get("porciones").unwrap_or_default(),
            margen_porcentaje: row.try_get::<f64, _>("margen_porcentaje").unwrap_or(0.0),
            precio_venta: row.try_get::<Option<f64>, _>("precio_venta").ok().flatten(),
        }
    };

    let rows_sql = "SELECT i.nombre, CAST(gi.cantidad AS DOUBLE), gi.unidad, CAST(gi.merma_porcentaje AS DOUBLE), i.unidad_base FROM guarnicion_ingredientes gi INNER JOIN ingredientes i ON gi.ingrediente_id = i.id WHERE gi.guarnicion_id = ?";
    let ri_rows = sqlx::query(rows_sql).bind(guarnicion_id).fetch_all(pool).await.map_err(|e| e.to_string())?;

    let mut ingredientes: Vec<CosteIngrediente> = Vec::new();
    let mut coste_total: f64 = 0.0;

    for row in ri_rows {
        let nombre: String = row.try_get(0).unwrap_or_default();
        let cantidad: f64 = row.try_get::<f64, _>(1).unwrap_or(0.0);
        let unidad: String = row.try_get(2).unwrap_or_default();
        let merma: f64 = row.try_get::<f64, _>(3).unwrap_or(0.0);
        let unidad_base: String = row.try_get(4).unwrap_or_default();

        let ingrediente_id: Option<i64> = sqlx::query_scalar("SELECT id FROM ingredientes WHERE nombre = ?")
            .bind(&nombre).fetch_optional(pool).await.map_err(|e| e.to_string())?;

        let precio_unitario: Option<f64> = if let Some(iid) = ingrediente_id {
            sqlx::query("SELECT CAST(precio_por_unidad_base AS DOUBLE) FROM ingrediente_precios WHERE ingrediente_id = ? AND es_predeterminado = 1 LIMIT 1")
                .bind(iid).fetch_optional(pool).await.map_err(|e| e.to_string())?
                .and_then(|r| r.try_get::<f64, _>(0).ok())
        } else {
            None
        };

        let cantidad_base = if unidad == unidad_base { cantidad }
        else if (unidad == "kg" && unidad_base == "g") || (unidad == "l" && unidad_base == "ml") { cantidad * 1000.0 }
        else if (unidad == "g" && unidad_base == "kg") || (unidad == "ml" && unidad_base == "l") { cantidad / 1000.0 }
        else { cantidad };

        let coste = if let Some(pu) = precio_unitario {
            cantidad_base * pu / (1.0 - merma / 100.0).max(0.01)
        } else { 0.0 };

        coste_total += coste;

        let precio_por_unidad_receta = precio_unitario.map(|pu| {
            if (unidad == "kg" && unidad_base == "g") || (unidad == "l" && unidad_base == "ml") { pu * 1000.0 }
            else if (unidad == "g" && unidad_base == "kg") || (unidad == "ml" && unidad_base == "l") { pu / 1000.0 }
            else { pu }
        });

        ingredientes.push(CosteIngrediente {
            ingrediente_nombre: nombre, cantidad, unidad, merma_porcentaje: merma,
            precio_unitario, precio_por_unidad_receta, coste,
        });
    }

    let margen = guarnicion.margen_porcentaje;
    let precio_venta = guarnicion.precio_venta;
    let porciones = guarnicion.porciones;
    let coste_porcion = if porciones > 0 { coste_total / porciones as f64 } else { coste_total };
    let precio_venta_sugerido = if margen < 100.0 && margen > 0.0 { coste_porcion / (1.0 - margen / 100.0) } else { coste_porcion * 2.0 };

    Ok(CosteGuarnicion { nombre: guarnicion.nombre, coste_total, porciones, coste_porcion, margen_porcentaje: margen, precio_venta, precio_venta_sugerido, ingredientes })
}

// ========================================
// FICHAS TECNICAS
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct FichaTecnica {
    pub id: i64,
    pub receta_id: i64,
    pub receta_nombre: Option<String>,
    pub codigo_interno: Option<String>,
    pub catalogado_en: Option<String>,
    pub fecha: Option<String>,
    pub descripcion: Option<String>,
    pub pasos_preparacion: Option<String>,
    pub conservacion: Option<String>,
    pub vida_util: Option<String>,
    pub fotos: Option<String>,
    pub notas_adicionales: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FichaTecnicaInput {
    pub receta_id: i64,
    pub codigo_interno: Option<String>,
    pub catalogado_en: Option<String>,
    pub fecha: Option<String>,
    pub descripcion: Option<String>,
    pub pasos_preparacion: Option<String>,
    pub conservacion: Option<String>,
    pub vida_util: Option<String>,
    pub fotos: Option<String>,
    pub notas_adicionales: Option<String>,
}

#[tauri::command]
async fn get_fichas_tecnicas() -> Result<Vec<FichaTecnica>, String> {
    let pool = &db::get_pool();
    let rows: Vec<FichaTecnica> = sqlx::query_as(
        "SELECT ft.id, ft.receta_id, r.nombre AS receta_nombre, ft.codigo_interno, ft.catalogado_en, DATE_FORMAT(ft.fecha, '%Y-%m-%d') AS fecha, ft.descripcion, ft.pasos_preparacion, ft.conservacion, ft.vida_util, CAST(ft.fotos AS CHAR) AS fotos, ft.notas_adicionales FROM fichas_tecnicas ft INNER JOIN recetas r ON ft.receta_id = r.id ORDER BY r.nombre"
    ).fetch_all(pool).await.map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
async fn get_ficha_tecnica(receta_id: i64) -> Result<Option<FichaTecnica>, String> {
    let pool = &db::get_pool();
    let row: Option<FichaTecnica> = sqlx::query_as(
        "SELECT ft.id, ft.receta_id, r.nombre AS receta_nombre, ft.codigo_interno, ft.catalogado_en, DATE_FORMAT(ft.fecha, '%Y-%m-%d') AS fecha, ft.descripcion, ft.pasos_preparacion, ft.conservacion, ft.vida_util, CAST(ft.fotos AS CHAR) AS fotos, ft.notas_adicionales FROM fichas_tecnicas ft INNER JOIN recetas r ON ft.receta_id = r.id WHERE ft.receta_id = ?"
    ).bind(receta_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    Ok(row)
}

#[tauri::command]
async fn create_ficha_tecnica(input: FichaTecnicaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query("INSERT INTO fichas_tecnicas (receta_id, codigo_interno, catalogado_en, fecha, descripcion, pasos_preparacion, conservacion, vida_util, fotos, notas_adicionales) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(input.receta_id).bind(&input.codigo_interno).bind(&input.catalogado_en).bind(&input.fecha).bind(&input.descripcion).bind(&input.pasos_preparacion).bind(&input.conservacion).bind(&input.vida_util).bind(&input.fotos).bind(&input.notas_adicionales)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_ficha_tecnica(id: i64, input: FichaTecnicaInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("UPDATE fichas_tecnicas SET codigo_interno = ?, catalogado_en = ?, fecha = ?, descripcion = ?, pasos_preparacion = ?, conservacion = ?, vida_util = ?, fotos = ?, notas_adicionales = ? WHERE id = ?")
        .bind(&input.codigo_interno).bind(&input.catalogado_en).bind(&input.fecha).bind(&input.descripcion).bind(&input.pasos_preparacion).bind(&input.conservacion).bind(&input.vida_util).bind(&input.fotos).bind(&input.notas_adicionales).bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_ficha_tecnica(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM fichas_tecnicas WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// FICHAS RECETA
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct FichaReceta {
    pub id: i64,
    pub receta_id: i64,
    pub receta_nombre: Option<String>,
    pub catalogado_en: Option<String>,
    pub fecha: Option<String>,
    pub fotos: Option<String>,
    pub notas_adicionales: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FichaRecetaInput {
    pub receta_id: i64,
    pub catalogado_en: Option<String>,
    pub fecha: Option<String>,
    pub fotos: Option<String>,
    pub notas_adicionales: Option<String>,
}

#[tauri::command]
async fn get_fichas_receta() -> Result<Vec<FichaReceta>, String> {
    let pool = &db::get_pool();
    let rows: Vec<FichaReceta> = sqlx::query_as(
        "SELECT fr.id, fr.receta_id, r.nombre AS receta_nombre, fr.catalogado_en, DATE_FORMAT(fr.fecha, '%Y-%m-%d') AS fecha, CAST(fr.fotos AS CHAR) AS fotos, fr.notas_adicionales FROM fichas_receta fr INNER JOIN recetas r ON fr.receta_id = r.id ORDER BY r.nombre"
    ).fetch_all(pool).await.map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
async fn create_ficha_receta(input: FichaRecetaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query("INSERT INTO fichas_receta (receta_id, catalogado_en, fecha, fotos, notas_adicionales) VALUES (?, ?, ?, ?, ?)")
        .bind(input.receta_id).bind(&input.catalogado_en).bind(&input.fecha).bind(&input.fotos).bind(&input.notas_adicionales)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_ficha_receta(id: i64, input: FichaRecetaInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("UPDATE fichas_receta SET catalogado_en = ?, fecha = ?, fotos = ?, notas_adicionales = ? WHERE id = ?")
        .bind(&input.catalogado_en).bind(&input.fecha).bind(&input.fotos).bind(&input.notas_adicionales).bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_ficha_receta(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM fichas_receta WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// VENTAS
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Venta {
    pub id: i64,
    pub fecha: String,
    pub plato_nombre: String,
    pub cantidad: i64,
    pub precio_unitario: f64,
    pub total_venta: f64,
    pub metodo_pago: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VentaInput {
    pub fecha: String,
    pub plato_nombre: String,
    pub cantidad: i64,
    pub precio_unitario: f64,
    pub total_venta: f64,
}

#[derive(Debug, Deserialize)]
pub struct VentaCSVRow {
    pub fecha: String,
    pub plato_nombre: String,
    pub cantidad: i64,
    pub precio_unitario: f64,
    pub total_venta: f64,
}

#[tauri::command]
async fn get_ventas(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<Venta>, String> {
    let pool = &db::get_pool();
    let sql = if let (Some(_), Some(_)) = (&fecha_desde, &fecha_hasta) {
        "SELECT v.id, DATE_FORMAT(v.fecha, '%Y-%m-%d') AS fecha, v.plato_nombre, v.cantidad, CAST(v.precio_unitario AS DOUBLE) AS precio_unitario, CAST(v.total_venta AS DOUBLE) AS total_venta, t.metodo_pago FROM ventas v LEFT JOIN caja_tickets t ON v.ticket_id = t.id WHERE v.fecha BETWEEN ? AND ? ORDER BY v.fecha DESC, v.plato_nombre"
    } else {
        "SELECT v.id, DATE_FORMAT(v.fecha, '%Y-%m-%d') AS fecha, v.plato_nombre, v.cantidad, CAST(v.precio_unitario AS DOUBLE) AS precio_unitario, CAST(v.total_venta AS DOUBLE) AS total_venta, t.metodo_pago FROM ventas v LEFT JOIN caja_tickets t ON v.ticket_id = t.id ORDER BY v.fecha DESC, v.plato_nombre"
    };
    let mut q = sqlx::query(sql);
    if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        q = q.bind(desde).bind(hasta);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Venta> = rows.iter().map(|r| {
        Venta {
            id: r.try_get("id").unwrap_or_default(),
            fecha: r.try_get("fecha").unwrap_or_default(),
            plato_nombre: r.try_get("plato_nombre").unwrap_or_default(),
            cantidad: r.try_get("cantidad").unwrap_or_default(),
            precio_unitario: r.try_get::<f64, _>("precio_unitario").unwrap_or(0.0),
            total_venta: r.try_get::<f64, _>("total_venta").unwrap_or(0.0),
            metodo_pago: r.try_get("metodo_pago").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn import_ventas(rows: Vec<VentaCSVRow>) -> Result<i64, String> {
    let pool = &db::get_pool();
    let mut count: i64 = 0;
    for row in rows {
        sqlx::query("INSERT INTO ventas (fecha, plato_nombre, cantidad, precio_unitario, total_venta) VALUES (?, ?, ?, ?, ?)")
            .bind(&row.fecha).bind(&row.plato_nombre).bind(row.cantidad).bind(row.precio_unitario).bind(row.total_venta)
            .execute(pool).await.map_err(|e| e.to_string())?;
        count += 1;
    }
    Ok(count)
}

#[tauri::command]
async fn delete_venta(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    // Verificar si la venta tiene ticket asociado
    let ticket_id: Option<i64> = sqlx::query_scalar("SELECT ticket_id FROM ventas WHERE id = ?")
        .bind(id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    if let Some(tid) = ticket_id {
        // Borrar todas las ventas del ticket y el ticket
        sqlx::query("DELETE FROM ventas WHERE ticket_id = ?").bind(tid)
            .execute(pool).await.map_err(|e| e.to_string())?;
        sqlx::query("DELETE FROM caja_tickets WHERE id = ?").bind(tid)
            .execute(pool).await.map_err(|e| e.to_string())?;
    } else {
        // Borrar solo la venta (era una venta manual, no de ticket)
        sqlx::query("DELETE FROM ventas WHERE id = ?").bind(id)
            .execute(pool).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct VentaPorPlato {
    pub plato_nombre: String,
    pub unidades_vendidas: i64,
    pub total_ingresos: f64,
}

#[tauri::command]
async fn get_ventas_por_plato(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<VentaPorPlato>, String> {
    let pool = &db::get_pool();
    let sql = if let (Some(_), Some(_)) = (&fecha_desde, &fecha_hasta) {
        "SELECT plato_nombre, CAST(SUM(cantidad) AS SIGNED) AS unidades_vendidas, CAST(SUM(total_venta) AS DOUBLE) AS total_ingresos FROM ventas WHERE fecha BETWEEN ? AND ? GROUP BY plato_nombre ORDER BY total_ingresos DESC"
    } else {
        "SELECT plato_nombre, CAST(SUM(cantidad) AS SIGNED) AS unidades_vendidas, CAST(SUM(total_venta) AS DOUBLE) AS total_ingresos FROM ventas GROUP BY plato_nombre ORDER BY total_ingresos DESC"
    };
    let mut q = sqlx::query(sql);
    if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        q = q.bind(desde).bind(hasta);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<VentaPorPlato> = rows.iter().map(|r| {
        VentaPorPlato {
            plato_nombre: r.try_get("plato_nombre").unwrap_or_default(),
            unidades_vendidas: r.try_get("unidades_vendidas").unwrap_or_default(),
            total_ingresos: r.try_get::<f64, _>("total_ingresos").unwrap_or(0.0),
        }
    }).collect();
    Ok(result)
}

// ========================================
// COSTE HELPER - cálculo correcto con conversiones y sub-recetas
// ========================================

fn calcular_coste_receta(pool: &sqlx::MySqlPool, receta_id: i64) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(f64, f64, f64), String>> + Send + '_>> {
    Box::pin(async move {
        // Devuelve (coste_total, coste_porcion, coste_envase_encargo)
        let receta_row = sqlx::query(
            "SELECT CAST(porciones AS DOUBLE) FROM recetas WHERE id = ?"
        ).bind(receta_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
        let porciones: f64 = receta_row.and_then(|r| r.try_get::<f64, _>(0).ok()).unwrap_or(1.0);

        let ri_rows = sqlx::query(
            "SELECT ri.id, ri.ingrediente_id, ri.sub_receta_id, CAST(ri.cantidad AS DOUBLE) AS cantidad, ri.unidad, CAST(ri.merma_porcentaje AS DOUBLE) AS merma, ri.tipo_envase FROM receta_ingredientes ri WHERE ri.receta_id = ?"
        ).bind(receta_id).fetch_all(pool).await.map_err(|e| e.to_string())?;

        let mut coste_total: f64 = 0.0;
        let mut coste_envase_porcion: f64 = 0.0;
        let mut coste_envase_encargo: f64 = 0.0;

        for row in ri_rows {
            let ingrediente_id: Option<i64> = row.try_get("ingrediente_id").ok().flatten();
            let sub_receta_id: Option<i64> = row.try_get("sub_receta_id").ok().flatten();
            let cantidad: f64 = row.try_get::<f64, _>("cantidad").unwrap_or(0.0);
            let unidad: String = row.try_get("unidad").unwrap_or_default();
            let merma: f64 = row.try_get::<f64, _>("merma").unwrap_or(0.0);
            let tipo_envase: Option<String> = row.try_get("tipo_envase").ok().flatten();

            if let Some(sub_rid) = sub_receta_id {
                // Sub-receta: calcular su coste recursivamente
                let sub_result = calcular_coste_receta(pool, sub_rid).await.unwrap_or((0.0, 0.0, 0.0));
                let sub_porciones: f64 = sqlx::query_scalar(
                    "SELECT CAST(porciones AS DOUBLE) FROM recetas WHERE id = ?"
                ).bind(sub_rid).fetch_optional(pool).await.ok().flatten().unwrap_or(1.0);
                let prop_coste = if sub_porciones > 0.0 { (cantidad / sub_porciones) * sub_result.0 / (1.0 - merma / 100.0).max(0.01) } else { 0.0 };
                coste_total += prop_coste;
            } else if let Some(iid) = ingrediente_id {
                // Ingrediente directo
                let info: Option<(f64, String)> = sqlx::query_as(
                    "SELECT CAST(ip.precio_por_unidad_base AS DOUBLE), i.unidad_base FROM ingrediente_precios ip INNER JOIN ingredientes i ON ip.ingrediente_id = i.id WHERE ip.ingrediente_id = ? AND ip.es_predeterminado = 1 LIMIT 1"
                ).bind(iid).fetch_optional(pool).await.ok().flatten();

                if let Some((precio, unidad_base)) = info {
                    // Convertir unidades
                    let cantidad_base = if unidad == unidad_base { cantidad }
                    else if (unidad == "kg" && unidad_base == "g") || (unidad == "l" && unidad_base == "ml") { cantidad * 1000.0 }
                    else if (unidad == "g" && unidad_base == "kg") || (unidad == "ml" && unidad_base == "l") { cantidad / 1000.0 }
                    else { cantidad };
                    let item_cost = cantidad_base * precio / (1.0 - merma / 100.0).max(0.01);
                    match tipo_envase.as_deref() {
                        Some("porcion") => coste_envase_porcion += item_cost,
                        Some("encargo") => coste_envase_encargo += item_cost,
                        _ => coste_total += item_cost,
                    }
                }
            }
        }

        let coste_porcion = if porciones > 0.0 { (coste_total + coste_envase_porcion) / porciones } else { coste_total + coste_envase_porcion };
        Ok((coste_total + coste_envase_porcion, coste_porcion, coste_envase_encargo))
    })
}

async fn buscar_precio_caja(pool: &sqlx::MySqlPool, plato_nombre: &str) -> Option<f64> {
    // El formato en ventas es "Categoria - Plato", extraer solo el plato
    let nombre_plato = if plato_nombre.contains(" - ") {
        plato_nombre.rsplit(" - ").next().unwrap_or(plato_nombre)
    } else {
        plato_nombre
    };

    // Buscar precio real desde caja_platos + caja_categorias
    let result: Option<f64> = sqlx::query_scalar(
        "SELECT c.precio + COALESCE(cp.plus, 0) FROM caja_platos cp INNER JOIN caja_categorias c ON cp.categoria_id = c.id WHERE cp.nombre = ? AND cp.activo = 1 LIMIT 1"
    ).bind(nombre_plato).fetch_optional(pool).await.ok().flatten();
    result
}

// ========================================
// MENU ENGINEERING (BCG Matrix)
// ========================================

#[derive(Debug, Serialize, Deserialize)]
pub struct MenuEngineeringItem {
    pub plato_nombre: String,
    pub receta_id: Option<i64>,
    pub unidades_vendidas: i64,
    pub margen_porcentaje: f64,
    pub margen_euros: f64,
    pub coste_porcion: f64,
    pub precio_venta: f64,
    pub categoria: String,
}

#[tauri::command]
async fn get_menu_engineering(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<MenuEngineeringItem>, String> {
    let pool = &db::get_pool();

    // Get sales per dish - solo tipo 'pedido' (sin encargos)
    let sql = if let (Some(_), Some(_)) = (&fecha_desde, &fecha_hasta) {
        "SELECT v.plato_nombre, CAST(SUM(v.cantidad) AS SIGNED) AS unidades_vendidas, CAST(SUM(v.total_venta) AS DOUBLE) AS total_ingresos FROM ventas v LEFT JOIN caja_tickets t ON v.ticket_id = t.id WHERE v.fecha BETWEEN ? AND ? AND (t.tipo = 'pedido' OR t.tipo IS NULL) GROUP BY v.plato_nombre"
    } else {
        "SELECT v.plato_nombre, CAST(SUM(v.cantidad) AS SIGNED) AS unidades_vendidas, CAST(SUM(v.total_venta) AS DOUBLE) AS total_ingresos FROM ventas v LEFT JOIN caja_tickets t ON v.ticket_id = t.id WHERE t.tipo = 'pedido' OR t.tipo IS NULL GROUP BY v.plato_nombre"
    };
    let mut q = sqlx::query(sql);
    if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        q = q.bind(desde).bind(hasta);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let ventas: Vec<VentaPorPlato> = rows.iter().map(|r| {
        VentaPorPlato {
            plato_nombre: r.try_get("plato_nombre").unwrap_or_default(),
            unidades_vendidas: r.try_get("unidades_vendidas").unwrap_or_default(),
            total_ingresos: r.try_get::<f64, _>("total_ingresos").unwrap_or(0.0),
        }
    }).collect();

    if ventas.is_empty() {
        return Ok(vec![]);
    }

    // Try to match each dish to a receta to get margin info
    let mut items: Vec<MenuEngineeringItem> = Vec::new();
    for v in &ventas {
        // Try to find matching receta
        let receta = sqlx::query(
            "SELECT r.id FROM recetas r WHERE r.nombre = SUBSTRING_INDEX(?, ' - ', -1) LIMIT 1"
        ).bind(&v.plato_nombre).fetch_optional(pool).await.map_err(|e| e.to_string())?;

        let receta_id: i64 = receta.map(|r| r.try_get("id").unwrap_or(0i64)).unwrap_or(0);

        // Get real selling price: first try Caja, fallback to actual average price from sales
        let mut precio_venta = buscar_precio_caja(pool, &v.plato_nombre)
            .await
            .unwrap_or(0.0);
        if precio_venta <= 0.0 && v.unidades_vendidas > 0 {
            precio_venta = v.total_ingresos / v.unidades_vendidas as f64;
        }

        // Calculate cost properly using helper
        let coste_porcion: f64 = if receta_id > 0 {
            calcular_coste_receta(pool, receta_id).await.unwrap_or((0.0, 0.0, 0.0)).1
        } else {
            0.0
        };

        let margen_euros = if precio_venta > 0.0 { precio_venta - coste_porcion } else { 0.0 };
        let margen_real = if precio_venta > 0.0 { ((precio_venta - coste_porcion) / precio_venta) * 100.0 } else { 0.0 };

        // BCG classification: usar la media en vez de mediana para mejor distribución
        let mean_units = ventas.iter().map(|v| v.unidades_vendidas as f64).sum::<f64>() / ventas.len() as f64;
        let popularidad_alta = (v.unidades_vendidas as f64) >= mean_units;
        let margen_alto = margen_real >= 40.0; // 40% threshold

        let categoria = match (popularidad_alta, margen_alto) {
            (true, true) => "estrella",
            (true, false) => "vaca",
            (false, true) => "enigma",
            (false, false) => "perro",
        };

        items.push(MenuEngineeringItem {
            plato_nombre: v.plato_nombre.clone(),
            receta_id: if receta_id > 0 { Some(receta_id) } else { None },
            unidades_vendidas: v.unidades_vendidas,
            margen_porcentaje: margen_real,
            margen_euros,
            coste_porcion,
            precio_venta,
            categoria: categoria.to_string(),
        });
    }

    Ok(items)
}

// ========================================
// CONTABILIDAD
// ========================================

#[derive(Debug, Serialize, Deserialize)]
pub struct DesglosePlato {
    pub plato_nombre: String,
    pub ingresos: f64,
    pub costes: f64,
    pub margen_bruto: f64,
    pub margen_porcentaje: f64,
    pub unidades_vendidas: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContabilidadData {
    pub total_ingresos: f64,
    pub total_costes_cogs: f64,
    pub margen_bruto_euros: f64,
    pub margen_bruto_porcentaje: f64,
    pub beneficio_bruto: f64,
    pub beneficio_neto: f64,
    pub num_platos_vendidos: i64,
    pub ticket_medio: f64,
    pub desglose_por_plato: Vec<DesglosePlato>,
    pub base_imponible: f64,
    pub total_iva: f64,
}

#[tauri::command]
async fn get_contabilidad(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<ContabilidadData, String> {
    let pool = &db::get_pool();

    let sql = if let (Some(_), Some(_)) = (&fecha_desde, &fecha_hasta) {
        "SELECT plato_nombre, CAST(SUM(cantidad) AS SIGNED) AS unidades_vendidas, CAST(SUM(total_venta) AS DOUBLE) AS total_ingresos FROM ventas WHERE fecha BETWEEN ? AND ? GROUP BY plato_nombre ORDER BY total_ingresos DESC"
    } else {
        "SELECT plato_nombre, CAST(SUM(cantidad) AS SIGNED) AS unidades_vendidas, CAST(SUM(total_venta) AS DOUBLE) AS total_ingresos FROM ventas GROUP BY plato_nombre ORDER BY total_ingresos DESC"
    };
    let mut q = sqlx::query(sql);
    if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        q = q.bind(desde).bind(hasta);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let ventas_por_plato: Vec<VentaPorPlato> = rows.iter().map(|r| {
        VentaPorPlato {
            plato_nombre: r.try_get("plato_nombre").unwrap_or_default(),
            unidades_vendidas: r.try_get("unidades_vendidas").unwrap_or_default(),
            total_ingresos: r.try_get::<f64, _>("total_ingresos").unwrap_or(0.0),
        }
    }).collect();

    let total_tickets: (i64,) = if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        sqlx::query_as("SELECT COUNT(DISTINCT fecha) FROM ventas WHERE fecha BETWEEN ? AND ?")
            .bind(desde).bind(hasta).fetch_one(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query_as("SELECT COUNT(DISTINCT fecha) FROM ventas")
            .fetch_one(pool).await.map_err(|e| e.to_string())?
    };

    let mut total_ingresos: f64 = 0.0;
    let mut total_costes: f64 = 0.0;
    let mut total_unidades: i64 = 0;
    let mut desglose: Vec<DesglosePlato> = Vec::new();

    for v in &ventas_por_plato {
        total_ingresos += v.total_ingresos;
        total_unidades += v.unidades_vendidas;

        // Find matching receta
        let receta = sqlx::query(
            "SELECT r.id FROM recetas r WHERE r.nombre = SUBSTRING_INDEX(?, ' - ', -1) LIMIT 1"
        ).bind(&v.plato_nombre).fetch_optional(pool).await.map_err(|e| e.to_string())?;
        let receta_id: i64 = receta.map(|r| r.try_get("id").unwrap_or(0i64)).unwrap_or(0);

        // Calculate cost properly using helper
        let coste_porcion: f64 = if receta_id > 0 {
            calcular_coste_receta(pool, receta_id).await.unwrap_or((0.0, 0.0, 0.0)).1
        } else {
            0.0
        };
        let coste_total_plato = coste_porcion * v.unidades_vendidas as f64;
        total_costes += coste_total_plato;

        let margen = v.total_ingresos - coste_total_plato;
        let margen_pct = if v.total_ingresos > 0.0 { (margen / v.total_ingresos) * 100.0 } else { 0.0 };

        desglose.push(DesglosePlato {
            plato_nombre: v.plato_nombre.clone(),
            ingresos: v.total_ingresos,
            costes: coste_total_plato,
            margen_bruto: margen,
            margen_porcentaje: margen_pct,
            unidades_vendidas: v.unidades_vendidas,
        });
    }

    let margen_bruto = total_ingresos - total_costes;
    let margen_bruto_pct = if total_ingresos > 0.0 { (margen_bruto / total_ingresos) * 100.0 } else { 0.0 };
    let ticket_medio = if total_tickets.0 > 0 { total_ingresos / total_tickets.0 as f64 } else { 0.0 };

    // IVA: asumimos 10% para comida (mayoría), 21% para alcohol
    // Por simplificar, calculamos base imponible asumiendo 10% IVA general
    let base_imponible = total_ingresos / 1.10;
    let total_iva = total_ingresos - base_imponible;

    Ok(ContabilidadData {
        total_ingresos,
        total_costes_cogs: total_costes,
        margen_bruto_euros: margen_bruto,
        margen_bruto_porcentaje: margen_bruto_pct,
        beneficio_bruto: margen_bruto,
        beneficio_neto: margen_bruto,
        num_platos_vendidos: total_unidades,
        ticket_medio,
        desglose_por_plato: desglose,
        base_imponible,
        total_iva,
    })
}

// ========================================
// DASHBOARD
// ========================================

#[derive(Debug, Serialize, Deserialize)]
pub struct DashboardData {
    pub total_recetas: i64,
    pub total_ingredientes: i64,
    pub total_proveedores: i64,
    pub food_cost_medio: Option<f64>,
    pub receta_mas_rentable: Option<String>,
    pub ingrediente_mas_caro: Option<String>,
    pub alertas_stock_bajo: Vec<String>,
    pub ultimos_albaranes: Vec<String>,
}

#[tauri::command]
async fn get_dashboard_data() -> Result<DashboardData, String> {
    let pool = &db::get_pool();

    let total_recetas: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM recetas")
        .fetch_one(pool).await.map_err(|e| e.to_string())?;

    let total_ingredientes: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM ingredientes")
        .fetch_one(pool).await.map_err(|e| e.to_string())?;

    let total_proveedores: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM proveedores")
        .fetch_one(pool).await.map_err(|e| e.to_string())?;

    // Average food cost across all recipes with prices
    let food_cost_medio: Option<f64> = sqlx::query(
        "SELECT CAST(AVG(CASE WHEN precio_venta > 0 THEN (coste.porce / precio_venta) * 100 END) AS DOUBLE) FROM (SELECT r.id, r.precio_venta, CAST(SUM(ri.cantidad * COALESCE(ip.precio_por_unidad_base, 0) / GREATEST(1 - ri.merma_porcentaje / 100, 0.01)) AS DOUBLE) AS porce FROM recetas r INNER JOIN receta_ingredientes ri ON r.id = ri.receta_id LEFT JOIN ingrediente_precios ip ON ri.ingrediente_id = ip.ingrediente_id AND ip.es_predeterminado = 1 GROUP BY r.id) AS coste"
    )
    .fetch_optional(pool).await.map_err(|e| e.to_string())?
    .and_then(|r| r.try_get::<f64, _>(0).ok());

    // Most profitable recipe (lowest food cost %)
    let receta_mas_rentable: Option<String> = sqlx::query_scalar(
        "SELECT r.nombre FROM recetas r INNER JOIN (SELECT ri.receta_id, SUM(ri.cantidad * COALESCE(ip.precio_por_unidad_base, 0) / GREATEST(1 - ri.merma_porcentaje / 100, 0.01)) AS coste FROM receta_ingredientes ri LEFT JOIN ingrediente_precios ip ON ri.ingrediente_id = ip.ingrediente_id AND ip.es_predeterminado = 1 GROUP BY ri.receta_id) AS c ON r.id = c.receta_id WHERE r.precio_venta > 0 ORDER BY (c.coste / r.precio_venta) ASC LIMIT 1"
    )
    .fetch_optional(pool).await.map_err(|e| e.to_string())?;

    // Most expensive ingredient (by price per base unit)
    let ingrediente_mas_caro: Option<String> = sqlx::query_scalar(
        "SELECT i.nombre FROM ingredientes i INNER JOIN ingrediente_precios ip ON i.id = ip.ingrediente_id AND ip.es_predeterminado = 1 ORDER BY ip.precio_por_unidad_base DESC LIMIT 1"
    )
    .fetch_optional(pool).await.map_err(|e| e.to_string())?;

    // Low stock alerts
    let alertas_rows: Vec<(String,)> = sqlx::query_as(
        "SELECT CONCAT(i.nombre, ' (', inv.stock_actual, ' ', inv.unidad, ')') FROM inventario inv INNER JOIN ingredientes i ON inv.ingrediente_id = i.id WHERE inv.stock_actual <= inv.stock_minimo"
    )
    .fetch_all(pool).await.map_err(|e| e.to_string())?;
    let alertas_stock_bajo: Vec<String> = alertas_rows.into_iter().map(|r| r.0).collect();

    // Recent albaranes
    let albaranes_rows: Vec<(String,)> = sqlx::query_as(
        "SELECT CONCAT('#', a.id, ' - ', p.nombre, ' (', DATE_FORMAT(a.fecha_recepcion, '%d/%m/%y'), ')') FROM albaranes a INNER JOIN proveedores p ON a.proveedor_id = p.id ORDER BY a.fecha_recepcion DESC LIMIT 5"
    )
    .fetch_all(pool).await.map_err(|e| e.to_string())?;
    let ultimos_albaranes: Vec<String> = albaranes_rows.into_iter().map(|r| r.0).collect();

    Ok(DashboardData {
        total_recetas: total_recetas.0,
        total_ingredientes: total_ingredientes.0,
        total_proveedores: total_proveedores.0,
        food_cost_medio,
        receta_mas_rentable,
        ingrediente_mas_caro,
        alertas_stock_bajo,
        ultimos_albaranes,
    })
}

// ========================================
// TRAZABILIDAD - LOTES
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct LoteIngrediente {
    pub id: i64,
    pub ingrediente_id: i64,
    pub ingrediente_nombre: Option<String>,
    pub proveedor_id: i64,
    pub proveedor_nombre: Option<String>,
    pub numero_lote: String,
    pub fecha_recepcion: String,
    pub fecha_caducidad: Option<String>,
    pub cantidad_recibida: f64,
    pub unidad: String,
    pub albaran_id: Option<i64>,
    pub notas: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoteInput {
    pub ingrediente_id: i64,
    pub proveedor_id: i64,
    pub numero_lote: String,
    pub fecha_recepcion: String,
    pub fecha_caducidad: Option<String>,
    pub cantidad_recibida: f64,
    pub unidad: String,
    pub albaran_id: Option<i64>,
    pub notas: Option<String>,
}

#[tauri::command]
async fn get_lotes(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<LoteIngrediente>, String> {
    let pool = &db::get_pool();
    let sql_with_dates = "SELECT l.id, l.ingrediente_id, i.nombre AS ingrediente_nombre, l.proveedor_id, p.nombre AS proveedor_nombre, l.numero_lote, DATE_FORMAT(l.fecha_recepcion, '%Y-%m-%d') AS fecha_recepcion, DATE_FORMAT(l.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, CAST(l.cantidad_recibida AS DOUBLE) AS cantidad_recibida, l.unidad, l.albaran_id, l.notas FROM lotes_ingredientes l LEFT JOIN ingredientes i ON l.ingrediente_id = i.id LEFT JOIN proveedores p ON l.proveedor_id = p.id WHERE l.fecha_recepcion BETWEEN ? AND ? ORDER BY l.fecha_recepcion DESC";
    let sql_no_dates = "SELECT l.id, l.ingrediente_id, i.nombre AS ingrediente_nombre, l.proveedor_id, p.nombre AS proveedor_nombre, l.numero_lote, DATE_FORMAT(l.fecha_recepcion, '%Y-%m-%d') AS fecha_recepcion, DATE_FORMAT(l.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, CAST(l.cantidad_recibida AS DOUBLE) AS cantidad_recibida, l.unidad, l.albaran_id, l.notas FROM lotes_ingredientes l LEFT JOIN ingredientes i ON l.ingrediente_id = i.id LEFT JOIN proveedores p ON l.proveedor_id = p.id ORDER BY l.fecha_recepcion DESC";
    let rows = if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        sqlx::query(sql_with_dates).bind(desde).bind(hasta).fetch_all(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query(sql_no_dates).fetch_all(pool).await.map_err(|e| e.to_string())?
    };
    let result: Vec<LoteIngrediente> = rows.iter().map(|r| {
        LoteIngrediente {
            id: r.try_get("id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            proveedor_id: r.try_get("proveedor_id").unwrap_or_default(),
            proveedor_nombre: r.try_get("proveedor_nombre").ok().flatten(),
            numero_lote: r.try_get("numero_lote").unwrap_or_default(),
            fecha_recepcion: r.try_get("fecha_recepcion").unwrap_or_default(),
            fecha_caducidad: r.try_get("fecha_caducidad").ok().flatten(),
            cantidad_recibida: r.try_get::<f64, _>("cantidad_recibida").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            albaran_id: r.try_get("albaran_id").ok().flatten(),
            notas: r.try_get("notas").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_lote(input: LoteInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query("INSERT INTO lotes_ingredientes (ingrediente_id, proveedor_id, numero_lote, fecha_recepcion, fecha_caducidad, cantidad_recibida, unidad, albaran_id, notas) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(input.ingrediente_id).bind(input.proveedor_id).bind(&input.numero_lote)
        .bind(&input.fecha_recepcion).bind(&input.fecha_caducidad)
        .bind(input.cantidad_recibida).bind(&input.unidad)
        .bind(input.albaran_id).bind(&input.notas)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_lote(id: i64, input: LoteInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("UPDATE lotes_ingredientes SET ingrediente_id = ?, proveedor_id = ?, numero_lote = ?, fecha_recepcion = ?, fecha_caducidad = ?, cantidad_recibida = ?, unidad = ?, albaran_id = ?, notas = ? WHERE id = ?")
        .bind(input.ingrediente_id).bind(input.proveedor_id).bind(&input.numero_lote)
        .bind(&input.fecha_recepcion).bind(&input.fecha_caducidad)
        .bind(input.cantidad_recibida).bind(&input.unidad)
        .bind(input.albaran_id).bind(&input.notas)
        .bind(id).execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_lote(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM lotes_ingredientes WHERE id = ?").bind(id).execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn generar_numero_lote() -> Result<String, String> {
    let pool = &db::get_pool();
    let today = chrono::Local::now().format("%Y%m%d").to_string();
    let prefix = format!("L-{}-", today);
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lotes_ingredientes WHERE numero_lote LIKE ?")
        .bind(format!("{}%", prefix))
        .fetch_one(pool).await.map_err(|e| e.to_string())?;
    Ok(format!("{}{:03}", prefix, count + 1))
}

#[tauri::command]
async fn get_lotes_proximos_caducar(dias: i32) -> Result<Vec<LoteIngrediente>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT l.id, l.ingrediente_id, i.nombre AS ingrediente_nombre, l.proveedor_id, p.nombre AS proveedor_nombre, l.numero_lote, DATE_FORMAT(l.fecha_recepcion, '%Y-%m-%d') AS fecha_recepcion, DATE_FORMAT(l.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, CAST(l.cantidad_recibida AS DOUBLE) AS cantidad_recibida, l.unidad, l.albaran_id, l.notas FROM lotes_ingredientes l LEFT JOIN ingredientes i ON l.ingrediente_id = i.id LEFT JOIN proveedores p ON l.proveedor_id = p.id WHERE l.fecha_caducidad IS NOT NULL AND l.fecha_caducidad <= DATE_ADD(CURDATE(), INTERVAL ? DAY) ORDER BY l.fecha_caducidad ASC";
    let rows = sqlx::query(sql).bind(dias).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<LoteIngrediente> = rows.iter().map(|r| {
        LoteIngrediente {
            id: r.try_get("id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            proveedor_id: r.try_get("proveedor_id").unwrap_or_default(),
            proveedor_nombre: r.try_get("proveedor_nombre").ok().flatten(),
            numero_lote: r.try_get("numero_lote").unwrap_or_default(),
            fecha_recepcion: r.try_get("fecha_recepcion").unwrap_or_default(),
            fecha_caducidad: r.try_get("fecha_caducidad").ok().flatten(),
            cantidad_recibida: r.try_get::<f64, _>("cantidad_recibida").unwrap_or(0.0),
            unidad: r.try_get("unidad").unwrap_or_default(),
            albaran_id: r.try_get("albaran_id").ok().flatten(),
            notas: r.try_get("notas").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

// ========================================
// TRAZABILIDAD - PRODUCCION
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Produccion {
    pub id: i64,
    pub receta_id: i64,
    pub receta_nombre: Option<String>,
    pub fecha_elaboracion: String,
    pub cantidad_producida: i32,
    pub lote_producto: String,
    pub fecha_caducidad: Option<String>,
    pub responsable: Option<String>,
    pub notas: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProduccionInput {
    pub receta_id: i64,
    pub fecha_elaboracion: String,
    pub cantidad_producida: i32,
    pub lote_producto: String,
    pub fecha_caducidad: Option<String>,
    pub responsable: Option<String>,
    pub notas: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ProduccionDetalle {
    pub id: i64,
    pub produccion_id: i64,
    pub lote_ingrediente_id: i64,
    pub lote_numero: Option<String>,
    pub ingrediente_nombre: Option<String>,
    pub cantidad_utilizada: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProduccionDetalleInput {
    pub lote_ingrediente_id: i64,
    pub cantidad_utilizada: f64,
}

#[tauri::command]
async fn get_produccion(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<Produccion>, String> {
    let pool = &db::get_pool();
    let rows: Vec<Produccion> = if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        sqlx::query_as("SELECT pr.id, pr.receta_id, r.nombre AS receta_nombre, DATE_FORMAT(pr.fecha_elaboracion, '%Y-%m-%d %H:%i') AS fecha_elaboracion, pr.cantidad_producida, pr.lote_producto, DATE_FORMAT(pr.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, pr.responsable, pr.notas FROM produccion pr LEFT JOIN recetas r ON pr.receta_id = r.id WHERE DATE(pr.fecha_elaboracion) BETWEEN ? AND ? ORDER BY pr.fecha_elaboracion DESC")
            .bind(desde).bind(hasta).fetch_all(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query_as("SELECT pr.id, pr.receta_id, r.nombre AS receta_nombre, DATE_FORMAT(pr.fecha_elaboracion, '%Y-%m-%d %H:%i') AS fecha_elaboracion, pr.cantidad_producida, pr.lote_producto, DATE_FORMAT(pr.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, pr.responsable, pr.notas FROM produccion pr LEFT JOIN recetas r ON pr.receta_id = r.id ORDER BY pr.fecha_elaboracion DESC")
            .fetch_all(pool).await.map_err(|e| e.to_string())?
    };
    Ok(rows)
}

#[tauri::command]
async fn create_produccion(input: ProduccionInput, detalles: Vec<ProduccionDetalleInput>) -> Result<i64, String> {
    let pool = &db::get_pool();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let result = sqlx::query("INSERT INTO produccion (receta_id, fecha_elaboracion, cantidad_producida, lote_producto, fecha_caducidad, responsable, notas) VALUES (?, ?, ?, ?, ?, ?, ?)")
        .bind(input.receta_id).bind(&input.fecha_elaboracion).bind(input.cantidad_producida)
        .bind(&input.lote_producto).bind(&input.fecha_caducidad)
        .bind(&input.responsable).bind(&input.notas)
        .execute(&mut *tx).await.map_err(|e| e.to_string())?;
    let produccion_id = result.last_insert_id() as i64;

    for d in &detalles {
        sqlx::query("INSERT INTO produccion_detalle (produccion_id, lote_ingrediente_id, cantidad_utilizada) VALUES (?, ?, ?)")
            .bind(produccion_id).bind(d.lote_ingrediente_id).bind(d.cantidad_utilizada)
            .execute(&mut *tx).await.map_err(|e| e.to_string())?;

        if d.cantidad_utilizada <= 0.0 {
            continue;
        }

        let lote: Option<(i64, String)> = sqlx::query_as("SELECT ingrediente_id, unidad FROM lotes_ingredientes WHERE id = ?")
            .bind(d.lote_ingrediente_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

        if let Some((ingrediente_id, unidad_lote)) = lote {
            aplicar_movimiento_stock(
                &mut tx,
                ingrediente_id,
                &unidad_lote,
                d.cantidad_utilizada,
                true,
                &format!("Producción {}", input.lote_producto),
                Some(input.receta_id),
                "Consumo por producción",
            )
            .await?;
        }
    }

    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(produccion_id)
}

#[tauri::command]
async fn delete_produccion(id: i64, restaurar_stock: bool) -> Result<(), String> {
    let pool = &db::get_pool();
    let mut tx = pool.begin().await.map_err(|e| e.to_string())?;

    let prod: Option<(i64, String)> = sqlx::query_as("SELECT COALESCE(receta_id, 0), COALESCE(lote_producto, '') FROM produccion WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| e.to_string())?;

    if restaurar_stock {
        if let Some((receta_id, lote_producto)) = prod {
            let rows = sqlx::query(
                "SELECT l.ingrediente_id, l.unidad, CAST(pd.cantidad_utilizada AS DOUBLE) AS cantidad FROM produccion_detalle pd INNER JOIN lotes_ingredientes l ON pd.lote_ingrediente_id = l.id WHERE pd.produccion_id = ?",
            )
            .bind(id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| e.to_string())?;

            for r in &rows {
                let ingrediente_id: i64 = r.try_get("ingrediente_id").map_err(|e| e.to_string())?;
                let unidad: String = r.try_get("unidad").map_err(|e| e.to_string())?;
                let cantidad: f64 = r.try_get::<f64, _>("cantidad").map_err(|e| e.to_string())?;
                if cantidad <= 0.0 {
                    continue;
                }
                aplicar_movimiento_stock(
                    &mut tx,
                    ingrediente_id,
                    &unidad,
                    cantidad,
                    false,
                    &format!("Borrado de producción {}", lote_producto),
                    Some(receta_id),
                    "Devolución por borrado de producción",
                )
                .await?;
            }
        }
    }

    sqlx::query("DELETE FROM produccion_detalle WHERE produccion_id = ?").bind(id).execute(&mut *tx).await.map_err(|e| e.to_string())?;
    sqlx::query("DELETE FROM produccion WHERE id = ?").bind(id).execute(&mut *tx).await.map_err(|e| e.to_string())?;
    tx.commit().await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_produccion_detalles(produccion_id: i64) -> Result<Vec<ProduccionDetalle>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT pd.id, pd.produccion_id, pd.lote_ingrediente_id, l.numero_lote AS lote_numero, i.nombre AS ingrediente_nombre, CAST(pd.cantidad_utilizada AS DOUBLE) AS cantidad_utilizada FROM produccion_detalle pd LEFT JOIN lotes_ingredientes l ON pd.lote_ingrediente_id = l.id LEFT JOIN ingredientes i ON l.ingrediente_id = i.id WHERE pd.produccion_id = ?";
    let rows = sqlx::query(sql).bind(produccion_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<ProduccionDetalle> = rows.iter().map(|r| {
        ProduccionDetalle {
            id: r.try_get("id").unwrap_or_default(),
            produccion_id: r.try_get("produccion_id").unwrap_or_default(),
            lote_ingrediente_id: r.try_get("lote_ingrediente_id").unwrap_or_default(),
            lote_numero: r.try_get("lote_numero").ok().flatten(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            cantidad_utilizada: r.try_get::<f64, _>("cantidad_utilizada").unwrap_or(0.0),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn generar_lote_produccion() -> Result<String, String> {
    let pool = &db::get_pool();
    let today = chrono::Local::now().format("%Y%m%d").to_string();
    let prefix = format!("P-{}-", today);
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM produccion WHERE lote_producto LIKE ?")
        .bind(format!("{}%", prefix))
        .fetch_one(pool).await.map_err(|e| e.to_string())?;
    Ok(format!("{}{:03}", prefix, count.0 + 1))
}

#[tauri::command]
async fn get_produccion_hoy() -> Result<Vec<Produccion>, String> {
    let pool = &db::get_pool();
    let rows: Vec<Produccion> = sqlx::query_as("SELECT pr.id, pr.receta_id, r.nombre AS receta_nombre, DATE_FORMAT(pr.fecha_elaboracion, '%Y-%m-%d %H:%i') AS fecha_elaboracion, pr.cantidad_producida, pr.lote_producto, DATE_FORMAT(pr.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, pr.responsable, pr.notas FROM produccion pr LEFT JOIN recetas r ON pr.receta_id = r.id WHERE DATE(pr.fecha_elaboracion) = CURDATE() ORDER BY pr.fecha_elaboracion DESC")
        .fetch_all(pool).await.map_err(|e| e.to_string())?;
    Ok(rows)
}

#[derive(Debug, Serialize)]
pub struct RellenoLinea {
    pub ingrediente_id: i64,
    pub ingrediente_nombre: String,
    pub lote_id: Option<i64>,
    pub lote_numero: Option<String>,
    pub cantidad: f64,
    pub unidad: String,
    pub sin_lote: bool,
    pub faltante: f64,
}

/// Rellena el detalle de una producción desde el escandallo de la receta:
/// un ingrediente físico por línea (sin sub-recetas ni envases), repartiendo
/// la necesidad entre los lotes más ANTIGUOS primero (por fecha de recepción)
/// y usando el saldo real de cada lote (recibido - ya consumido).
#[tauri::command]
async fn rellenar_detalle_desde_receta(receta_id: i64) -> Result<Vec<RellenoLinea>, String> {
    let pool = &db::get_pool();

    let lineas: Vec<(i64, String, f64, String)> = sqlx::query_as(
        "SELECT ri.ingrediente_id, i.nombre, CAST(ri.cantidad AS DOUBLE) AS cantidad, ri.unidad
         FROM receta_ingredientes ri
         INNER JOIN ingredientes i ON i.id = ri.ingrediente_id
         WHERE ri.receta_id = ? AND ri.ingrediente_id IS NOT NULL
           AND ri.sub_receta_id IS NULL AND ri.tipo_envase IS NULL
         ORDER BY ri.orden",
    )
    .bind(receta_id)
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;

    let mut resultado: Vec<RellenoLinea> = Vec::new();

    for (ingrediente_id, nombre, necesidad, unidad_linea) in lineas {
        let lotes: Vec<(i64, String, String, f64)> = sqlx::query_as(
            "SELECT l.id, l.numero_lote, l.unidad,
                    CAST((l.cantidad_recibida - COALESCE(
                        (SELECT SUM(pd.cantidad_utilizada) FROM produccion_detalle pd WHERE pd.lote_ingrediente_id = l.id), 0
                    )) AS DOUBLE) AS saldo
             FROM lotes_ingredientes l
             WHERE l.ingrediente_id = ?
             ORDER BY l.fecha_recepcion ASC, l.id ASC",
        )
        .bind(ingrediente_id)
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;

        let mut pendiente = necesidad;
        let mut creadas = 0usize;

        for (lote_id, numero_lote, unidad_lote, saldo) in &lotes {
            if pendiente <= 0.0001 {
                break;
            }
            let saldo_en_linea = convertir_unidad(*saldo, unidad_lote, &unidad_linea);
            if saldo_en_linea <= 0.0001 {
                continue; // lote agotado
            }
            let toma = pendiente.min(saldo_en_linea);
            let cantidad_lote = convertir_unidad(toma, &unidad_linea, unidad_lote);
            resultado.push(RellenoLinea {
                ingrediente_id,
                ingrediente_nombre: nombre.clone(),
                lote_id: Some(*lote_id),
                lote_numero: Some(numero_lote.clone()),
                cantidad: (cantidad_lote * 1000.0).round() / 1000.0,
                unidad: unidad_lote.clone(),
                sin_lote: false,
                faltante: 0.0,
            });
            pendiente -= toma;
            creadas += 1;
        }

        if pendiente > 0.0001 {
            if creadas == 0 {
                // Sin ningún lote de este ingrediente
                resultado.push(RellenoLinea {
                    ingrediente_id,
                    ingrediente_nombre: nombre.clone(),
                    lote_id: None,
                    lote_numero: None,
                    cantidad: necesidad,
                    unidad: unidad_linea.clone(),
                    sin_lote: true,
                    faltante: (pendiente * 1000.0).round() / 1000.0,
                });
            } else {
                // Cubierto parcialmente: se avisa en la última fila creada
                if let Some(ultima) = resultado.iter_mut().rev().find(|r| r.ingrediente_id == ingrediente_id) {
                    ultima.faltante = (pendiente * 1000.0).round() / 1000.0;
                }
            }
        }
    }

    Ok(resultado)
}

// ========================================
// ETIQUETAS
// ========================================

#[derive(Debug, Serialize, Deserialize)]
pub struct EtiquetaData {
    pub produccion_id: i64,
    pub receta_nombre: String,
    pub lote_producto: String,
    pub fecha_elaboracion: String,
    pub fecha_caducidad: Option<String>,
    pub ingredientes: Vec<String>,
    pub alergenos: Vec<String>,
    pub conservacion: Option<String>,
    pub regeneracion: Option<String>,
    pub responsable: Option<String>,
}

#[tauri::command]
async fn get_etiqueta_data(produccion_id: i64) -> Result<EtiquetaData, String> {
    let pool = &db::get_pool();

    let prod: Option<Produccion> = sqlx::query_as("SELECT pr.id, pr.receta_id, r.nombre AS receta_nombre, DATE_FORMAT(pr.fecha_elaboracion, '%Y-%m-%d %H:%i') AS fecha_elaboracion, pr.cantidad_producida, pr.lote_producto, DATE_FORMAT(pr.fecha_caducidad, '%Y-%m-%d') AS fecha_caducidad, pr.responsable, pr.notas FROM produccion pr LEFT JOIN recetas r ON pr.receta_id = r.id WHERE pr.id = ?")
        .bind(produccion_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    let prod = prod.ok_or("Producción no encontrada")?;

    // Get ingredient names from recipe
    let ingredientes: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT i.nombre FROM receta_ingredientes ri LEFT JOIN ingredientes i ON ri.ingrediente_id = i.id WHERE ri.receta_id = ? AND i.nombre IS NOT NULL"
    ).bind(prod.receta_id).fetch_all(pool).await.map_err(|e| e.to_string())?;

    // Get allergens from recipe ingredients
    let alergenos: Vec<(String,)> = sqlx::query_as(
        "SELECT DISTINCT i.alergenos FROM receta_ingredientes ri LEFT JOIN ingredientes i ON ri.ingrediente_id = i.id WHERE ri.receta_id = ? AND i.alergenos IS NOT NULL AND i.alergenos != '' AND i.alergenos != '[]'"
    ).bind(prod.receta_id).fetch_all(pool).await.map_err(|e| e.to_string())?;

    // Parse allergens from JSON arrays
    let mut all_alergenos: Vec<String> = Vec::new();
    for (alerg_json,) in alergenos {
        if let Ok(arr) = serde_json::from_str::<Vec<String>>(&alerg_json) {
            for a in arr {
                if !all_alergenos.contains(&a) {
                    all_alergenos.push(a);
                }
            }
        }
    }

    // Get conservacion from ficha tecnica
    let conservacion: Option<(Option<String>,)> = sqlx::query_as(
        "SELECT conservacion FROM fichas_tecnicas WHERE receta_id = ?"
    ).bind(prod.receta_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;

    // Regeneracion del escandallo (recetas)
    let regeneracion: Option<(Option<String>,)> = sqlx::query_as(
        "SELECT regeneracion FROM recetas WHERE id = ?"
    ).bind(prod.receta_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;

    Ok(EtiquetaData {
        produccion_id: prod.id,
        receta_nombre: prod.receta_nombre.unwrap_or_default(),
        lote_producto: prod.lote_producto,
        fecha_elaboracion: prod.fecha_elaboracion,
        fecha_caducidad: prod.fecha_caducidad,
        ingredientes: ingredientes.into_iter().map(|(n,)| n).collect(),
        alergenos: all_alergenos,
        conservacion: conservacion.and_then(|(c,)| c),
        regeneracion: regeneracion.and_then(|(r,)| r),
        responsable: prod.responsable,
    })
}

// ========================================
// CONFIGURACION
// ========================================

#[tauri::command]
fn get_db_configs() -> Vec<db::DbConfig> {
    db::get_all_configs()
}

#[tauri::command]
fn add_db_config(config: db::DbConfig) -> Vec<db::DbConfig> {
    db::add_config(config)
}

#[tauri::command]
fn update_db_config(config: db::DbConfig) -> Vec<db::DbConfig> {
    db::update_config(config)
}

#[tauri::command]
fn delete_db_config(id: String) -> Vec<db::DbConfig> {
    db::delete_config(&id)
}

#[tauri::command]
fn set_active_db(id: String) -> Vec<db::DbConfig> {
    db::set_active(&id)
}

#[tauri::command]
async fn test_db_connection(config: db::DbConfig) -> Result<String, String> {
    let url = db::build_url_public(&config);
    println!("[DB] test_db_connection: Probando {}@{}:{}/{}", config.usuario, config.host, config.puerto, config.base_datos);
    let pool = sqlx::mysql::MySqlPool::connect(&url)
        .await
        .map_err(|e| {
            let msg = format!("Error de conexión: {}", e);
            println!("[DB] test_db_connection ERROR: {}", msg);
            msg
        })?;
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .map_err(|e| format!("Error en query de prueba: {}", e))?;
    pool.close().await;
    println!("[DB] test_db_connection: OK");
    Ok("Conexión exitosa".to_string())
}

#[tauri::command]
async fn activate_and_switch_db(id: String) -> Result<Vec<db::DbConfig>, String> {
    let configs = db::set_active(&id);
    let active = configs.iter().find(|c| c.activa).ok_or("No hay config activa")?;
    db::switch_db(active).await.map_err(|e| e.to_string())?;
    Ok(configs)
}

// ========================================
// IMPRESORAS
// ========================================

#[derive(Serialize, Deserialize)]
struct PrinterInfo {
    name: String,
    is_default: bool,
}

#[tauri::command]
async fn get_printers() -> Result<Vec<PrinterInfo>, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let output = std::process::Command::new("powershell")
            .args(["-Command", "Get-Printer | Select-Object Name, Default | ConvertTo-Json"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        if stdout.trim().is_empty() {
            return Ok(vec![]);
        }
        let printers: Vec<PrinterInfo> = if stdout.trim().starts_with('[') {
            serde_json::from_str(&stdout).map_err(|e| e.to_string())?
        } else {
            let p: PrinterInfo = serde_json::from_str(&stdout).map_err(|e| e.to_string())?;
            vec![p]
        };
        return Ok(printers);
    }
    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("lpstat")
            .args(["-p"])
            .output()
            .map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let default_output = std::process::Command::new("lpstat")
            .args(["-d"])
            .output()
            .map_err(|e| e.to_string())?;
        let default_str = String::from_utf8_lossy(&default_output.stdout).to_string();
        let default_name = default_str.trim().trim_start_matches("system default destination: ").trim().to_string();
        let mut printers = vec![];
        for line in stdout.lines() {
            if line.starts_with("printer ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    printers.push(PrinterInfo {
                        name: parts[1].to_string(),
                        is_default: parts[1] == default_name,
                    });
                }
            }
        }
        return Ok(printers);
    }
}

#[tauri::command]
async fn print_pdf_file(path: String, printer_name: Option<String>) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let printer_arg = printer_name.unwrap_or_default();
        let ps_script = if printer_arg.is_empty() {
            format!("Start-Process -FilePath '{}' -Verb Print", path)
        } else {
            format!(
                "Start-Process -FilePath '{}' -Verb PrintTo -ArgumentList '{}'",
                path, printer_arg
            )
        };
        let output = std::process::Command::new("powershell")
            .args(["-Command", &ps_script])
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok("Impresión enviada".to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
    #[cfg(target_os = "linux")]
    {
        let mut args = vec![];
        if let Some(ref name) = printer_name {
            args.push("-d");
            args.push(name);
        }
        args.push(&path);
        let output = std::process::Command::new("lp")
            .args(&args)
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok("Impresión enviada".to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }
}

// ========================================
// CAJA - SISTEMA DE VENTAS POR CATEGORÍA
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CajaCategoria {
    pub id: i64,
    pub nombre: String,
    pub precio: f64,
    pub plus: f64,
    pub orden: i32,
    pub activa: bool,
}

#[derive(Debug, Deserialize)]
pub struct CajaCategoriaInput {
    pub nombre: String,
    pub precio: f64,
    pub plus: f64,
    pub orden: Option<i32>,
    pub activa: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PlatoCaja {
    pub id: i64,
    pub categoria_id: i64,
    pub receta_id: Option<i64>,
    pub nombre: String,
    pub plus: f64,
    pub activo: bool,
    pub activo_pedido: bool,
    pub activo_encargo: bool,
    pub foto: Option<String>,
    pub iva_porcentaje: f64,
    pub precio_venta_entero: Option<f64>,
    pub tipo_receta: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PlatoCajaInput {
    pub categoria_id: i64,
    pub receta_id: Option<i64>,
    pub nombre: String,
    pub plus: Option<f64>,
    pub activo: Option<bool>,
    pub activo_pedido: Option<bool>,
    pub activo_encargo: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CajaTicketItem {
    pub categoria: String,
    pub descripcion: String,
    pub cantidad: i64,
    pub precio_unitario: f64,
    pub subtotal: f64,
    pub iva_porcentaje: f64,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CajaTicket {
    pub id: i64,
    pub fecha: String,
    pub hora: String,
    pub total: f64,
    pub items: String,
    pub notas: Option<String>,
    pub metodo_pago: Option<String>,
    pub tipo: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CajaTicketInput {
    pub items: Vec<CajaTicketItem>,
    pub total: f64,
    pub notas: Option<String>,
    pub metodo_pago: Option<String>,
    pub tipo: Option<String>,
    #[serde(default)]
    pub fecha: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CajaResumen {
    pub total_vendido: f64,
    pub num_tickets: i64,
    pub ticket_medio: f64,
    pub por_categoria: Vec<CajaCategoriaResumen>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CajaCategoriaResumen {
    pub categoria: String,
    pub total: f64,
    pub cantidad: i64,
}

#[tauri::command]
async fn get_caja_categorias() -> Result<Vec<CajaCategoria>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT id, nombre, CAST(precio AS DOUBLE) AS precio, CAST(plus AS DOUBLE) AS plus, orden, activa FROM caja_categorias ORDER BY orden, nombre";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<CajaCategoria> = rows.iter().map(|r| {
        CajaCategoria {
            id: r.try_get("id").unwrap_or_default(),
            nombre: r.try_get("nombre").unwrap_or_default(),
            precio: r.try_get::<f64, _>("precio").unwrap_or(0.0),
            plus: r.try_get::<f64, _>("plus").unwrap_or(0.0),
            orden: r.try_get("orden").unwrap_or_default(),
            activa: r.try_get("activa").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_categoria_caja(input: CajaCategoriaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let max_orden: (Option<i32>,) = sqlx::query_as("SELECT MAX(orden) FROM caja_categorias")
        .fetch_one(pool).await.map_err(|e| e.to_string())?;
    let orden = input.orden.unwrap_or(max_orden.0.unwrap_or(0) + 1);
    let result = sqlx::query(
        "INSERT INTO caja_categorias (nombre, precio, plus, orden, activa) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&input.nombre).bind(input.precio).bind(input.plus)
    .bind(orden).bind(input.activa.unwrap_or(true))
    .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_categoria_caja(id: i64, input: CajaCategoriaInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE caja_categorias SET nombre = ?, precio = ?, plus = ?, orden = ?, activa = ? WHERE id = ?"
    )
    .bind(&input.nombre).bind(input.precio).bind(input.plus)
    .bind(input.orden.unwrap_or(0)).bind(input.activa.unwrap_or(true))
    .bind(id)
    .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_categoria_caja(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM caja_categorias WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_caja_tickets(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<CajaTicket>, String> {
    let pool = &db::get_pool();
    let sql = if let (Some(_), Some(_)) = (&fecha_desde, &fecha_hasta) {
        "SELECT id, DATE_FORMAT(fecha, '%Y-%m-%d') AS fecha, CAST(hora AS CHAR) AS hora, CAST(total AS DOUBLE) AS total, CAST(items AS CHAR) AS items, notas, metodo_pago, tipo FROM caja_tickets WHERE fecha BETWEEN ? AND ? ORDER BY fecha DESC, hora DESC"
    } else {
        "SELECT id, DATE_FORMAT(fecha, '%Y-%m-%d') AS fecha, CAST(hora AS CHAR) AS hora, CAST(total AS DOUBLE) AS total, CAST(items AS CHAR) AS items, notas, metodo_pago, tipo FROM caja_tickets ORDER BY fecha DESC, hora DESC"
    };
    let mut q = sqlx::query(sql);
    if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        q = q.bind(desde).bind(hasta);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<CajaTicket> = rows.iter().map(|r| {
        CajaTicket {
            id: r.try_get("id").unwrap_or_default(),
            fecha: r.try_get("fecha").unwrap_or_default(),
            hora: r.try_get("hora").unwrap_or_default(),
            total: r.try_get::<f64, _>("total").unwrap_or(0.0),
            items: r.try_get("items").unwrap_or_default(),
            notas: r.try_get("notas").ok().flatten(),
            metodo_pago: r.try_get("metodo_pago").ok().flatten(),
            tipo: r.try_get("tipo").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn get_caja_tickets_con_ventas(fecha_desde: Option<String>, fecha_hasta: Option<String>) -> Result<Vec<CajaTicket>, String> {
    let pool = &db::get_pool();
    let sql = if let (Some(_), Some(_)) = (&fecha_desde, &fecha_hasta) {
        "SELECT t.id, DATE_FORMAT(t.fecha, '%Y-%m-%d') AS fecha, CAST(t.hora AS CHAR) AS hora, CAST(t.total AS DOUBLE) AS total, CAST(t.items AS CHAR) AS items, t.notas, t.metodo_pago, t.tipo FROM caja_tickets t WHERE t.fecha BETWEEN ? AND ? AND EXISTS (SELECT 1 FROM ventas v WHERE v.ticket_id = t.id) ORDER BY fecha DESC, hora DESC"
    } else {
        "SELECT t.id, DATE_FORMAT(t.fecha, '%Y-%m-%d') AS fecha, CAST(t.hora AS CHAR) AS hora, CAST(t.total AS DOUBLE) AS total, CAST(t.items AS CHAR) AS items, t.notas, t.metodo_pago, t.tipo FROM caja_tickets t WHERE EXISTS (SELECT 1 FROM ventas v WHERE v.ticket_id = t.id) ORDER BY fecha DESC, hora DESC"
    };
    let mut q = sqlx::query(sql);
    if let (Some(desde), Some(hasta)) = (&fecha_desde, &fecha_hasta) {
        q = q.bind(desde).bind(hasta);
    }
    let rows = q.fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<CajaTicket> = rows.iter().map(|r| {
        CajaTicket {
            id: r.try_get("id").unwrap_or_default(),
            fecha: r.try_get("fecha").unwrap_or_default(),
            hora: r.try_get("hora").unwrap_or_default(),
            total: r.try_get::<f64, _>("total").unwrap_or(0.0),
            items: r.try_get("items").unwrap_or_default(),
            notas: r.try_get("notas").ok().flatten(),
            metodo_pago: r.try_get("metodo_pago").ok().flatten(),
            tipo: r.try_get("tipo").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_caja_ticket(input: CajaTicketInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let now = chrono::Local::now();
    let fecha = input.fecha.clone().filter(|f| !f.is_empty()).unwrap_or_else(|| now.format("%Y-%m-%d").to_string());
    let hora = now.format("%H:%M:%S").to_string();
    let items_json = serde_json::to_string(&input.items).map_err(|e| e.to_string())?;

    let result = sqlx::query(
        "INSERT INTO caja_tickets (fecha, hora, total, items, notas, metodo_pago, tipo) VALUES (?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(&fecha).bind(&hora).bind(input.total)
    .bind(&items_json).bind(&input.notas).bind(input.metodo_pago.as_deref().unwrap_or("efectivo")).bind(input.tipo.as_deref().unwrap_or("pedido"))
    .execute(pool).await.map_err(|e| e.to_string())?;
    let ticket_id = result.last_insert_id() as i64;

    for item in &input.items {
        let plato = format!("{} - {}", item.categoria, item.descripcion);
        sqlx::query(
            "INSERT INTO ventas (ticket_id, fecha, plato_nombre, cantidad, precio_unitario, total_venta) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(ticket_id).bind(&fecha).bind(&plato).bind(item.cantidad)
        .bind(item.precio_unitario).bind(item.subtotal)
        .execute(pool).await.map_err(|e| e.to_string())?;

        // Descontar envases de porción del inventario
        // Buscar el plato en caja_platos para obtener su receta
        let plato_receta: Option<i64> = sqlx::query_scalar(
            "SELECT receta_id FROM caja_platos WHERE nombre = ? AND activo = 1 LIMIT 1"
        ).bind(&item.descripcion).fetch_optional(pool).await.ok().flatten();

        if let Some(receta_id) = plato_receta {
            // Obtener envases de porción de esta receta
            let envases = sqlx::query(
                "SELECT ri.ingrediente_id, CAST(ri.cantidad AS DOUBLE) AS cantidad, ri.unidad, i.unidad_base FROM receta_ingredientes ri INNER JOIN ingredientes i ON ri.ingrediente_id = i.id WHERE ri.receta_id = ? AND ri.tipo_envase = 'porcion' AND ri.ingrediente_id IS NOT NULL"
            ).bind(receta_id).fetch_all(pool).await.unwrap_or_default();

            for envase in &envases {
                let ingrediente_id: i64 = envase.try_get("ingrediente_id").unwrap_or(0);
                let cantidad_envase: f64 = envase.try_get::<f64, _>("cantidad").unwrap_or(0.0);
                if ingrediente_id == 0 || cantidad_envase == 0.0 { continue; }

                // Descontar del inventario (1 envase por unidad vendida)
                let cantidad_total = cantidad_envase * item.cantidad as f64;
                sqlx::query("UPDATE inventario SET stock_actual = GREATEST(stock_actual - ?, 0), ultima_actualizacion = CURRENT_TIMESTAMP WHERE ingrediente_id = ?")
                    .bind(cantidad_total).bind(ingrediente_id)
                    .execute(pool).await.ok();

                // Registrar movimiento
                sqlx::query("INSERT INTO inventario_movimientos (ingrediente_id, tipo, cantidad, referencia, notas) VALUES (?, 'salida', ?, ?, ?)")
                    .bind(ingrediente_id).bind(cantidad_total)
                    .bind(format!("Ticket #{}", ticket_id))
                    .bind(format!("Envase porción: {} x{}", item.descripcion, item.cantidad))
                    .execute(pool).await.ok();
            }
        }
    }

    Ok(ticket_id)
}

#[tauri::command]
async fn delete_caja_ticket(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    // Se borran SOLO las ventas de este ticket. (Antes había un bucle que
    // borraba también ventas de otros tickets con fecha/plato/precio igual y
    // dejaba los tickets vivos con las líneas incompletas.)
    sqlx::query("DELETE FROM ventas WHERE ticket_id = ?")
        .bind(id).execute(pool).await.map_err(|e| e.to_string())?;
    sqlx::query("DELETE FROM caja_tickets WHERE id = ?")
        .bind(id).execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_caja_resumen(fecha: Option<String>) -> Result<CajaResumen, String> {
    let pool = &db::get_pool();
    let target_date = fecha.unwrap_or_else(|| chrono::Local::now().format("%Y-%m-%d").to_string());

    let stats_row = sqlx::query("SELECT COALESCE(SUM(total), 0) + 0.0 AS total_sum, COUNT(*) AS cnt FROM caja_tickets WHERE fecha = ?")
        .bind(&target_date).fetch_one(pool).await.map_err(|e| e.to_string())?;
    let total_sum: f64 = stats_row.try_get::<f64, _>("total_sum").unwrap_or(0.0);
    let cnt: i64 = stats_row.try_get("cnt").unwrap_or(0);
    let ticket_medio = if cnt > 0 { total_sum / cnt as f64 } else { 0.0 };

    let cat_rows = sqlx::query(
        "SELECT sub.categoria, CAST(SUM(sub.subtotal) AS DOUBLE) AS total, CAST(SUM(sub.cantidad) AS SIGNED) AS cantidad
         FROM (
             SELECT CAST(JSON_UNQUOTE(JSON_EXTRACT(item, '$.categoria')) AS CHAR) AS categoria,
                    CAST(JSON_UNQUOTE(JSON_EXTRACT(item, '$.cantidad')) AS UNSIGNED) AS cantidad,
                    CAST(JSON_UNQUOTE(JSON_EXTRACT(item, '$.subtotal')) AS DOUBLE) AS subtotal
             FROM caja_tickets t,
             JSON_TABLE(t.items, '$[*]' COLUMNS (item JSON PATH '$')) AS jt
             WHERE t.fecha = ?
         ) AS sub
         GROUP BY sub.categoria"
    ).bind(&target_date).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let por_categoria: Vec<CajaCategoriaResumen> = cat_rows.iter().map(|r| {
        CajaCategoriaResumen {
            categoria: r.try_get("categoria").unwrap_or_default(),
            total: r.try_get::<f64, _>("total").unwrap_or(0.0),
            cantidad: r.try_get("cantidad").unwrap_or_default(),
        }
    }).collect();

    Ok(CajaResumen {
        total_vendido: total_sum,
        num_tickets: cnt,
        ticket_medio,
        por_categoria,
    })
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RecetaBasic {
    pub id: i64,
    pub nombre: String,
    pub categoria: Option<String>,
    pub tipo_receta: Option<String>,
}

#[tauri::command]
async fn get_recetas_basic() -> Result<Vec<RecetaBasic>, String> {
    let pool = &db::get_pool();
    let rows: Vec<RecetaBasic> = sqlx::query_as(
        "SELECT id, nombre, categoria, tipo_receta FROM recetas ORDER BY categoria, nombre"
    ).fetch_all(pool).await.map_err(|e| e.to_string())?;
    Ok(rows)
}

// ========================================
// CAJA - PLATOS
// ========================================

#[tauri::command]
async fn get_platos_caja(categoria_id: Option<i64>) -> Result<Vec<PlatoCaja>, String> {
    let pool = &db::get_pool();
    let base_sql = "SELECT cp.id, cp.categoria_id, cp.receta_id, cp.nombre, CAST(cp.plus AS DOUBLE) AS plus, cp.activo, COALESCE(cp.activo_pedido, TRUE) AS activo_pedido, COALESCE(cp.activo_encargo, TRUE) AS activo_encargo, CAST(fr.fotos AS CHAR) AS foto, COALESCE(CAST(r.iva_porcentaje AS DOUBLE), 10.0) AS iva_porcentaje, CAST(r.precio_venta_entero AS DOUBLE) AS precio_venta_entero, COALESCE(r.tipo_receta, 'pedido') AS tipo_receta FROM caja_platos cp LEFT JOIN fichas_receta fr ON cp.receta_id = fr.receta_id LEFT JOIN recetas r ON cp.receta_id = r.id";
    let rows: Vec<PlatoCaja> = if let Some(cat_id) = categoria_id {
        sqlx::query_as(
            &format!("{} WHERE cp.categoria_id = ? AND cp.activo = 1 ORDER BY cp.nombre", base_sql)
        ).bind(cat_id).fetch_all(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query_as(
            &format!("{} WHERE cp.activo = 1 ORDER BY cp.categoria_id, cp.nombre", base_sql)
        ).fetch_all(pool).await.map_err(|e| e.to_string())?
    };
    Ok(rows)
}

#[tauri::command]
async fn get_platos_caja_todos(categoria_id: Option<i64>) -> Result<Vec<PlatoCaja>, String> {
    let pool = &db::get_pool();
    let base_sql = "SELECT cp.id, cp.categoria_id, cp.receta_id, cp.nombre, CAST(cp.plus AS DOUBLE) AS plus, cp.activo, COALESCE(cp.activo_pedido, TRUE) AS activo_pedido, COALESCE(cp.activo_encargo, TRUE) AS activo_encargo, CAST(fr.fotos AS CHAR) AS foto, COALESCE(CAST(r.iva_porcentaje AS DOUBLE), 10.0) AS iva_porcentaje, CAST(r.precio_venta_entero AS DOUBLE) AS precio_venta_entero, COALESCE(r.tipo_receta, 'pedido') AS tipo_receta FROM caja_platos cp LEFT JOIN fichas_receta fr ON cp.receta_id = fr.receta_id LEFT JOIN recetas r ON cp.receta_id = r.id";
    let rows: Vec<PlatoCaja> = if let Some(cat_id) = categoria_id {
        sqlx::query_as(
            &format!("{} WHERE cp.categoria_id = ? ORDER BY cp.activo DESC, cp.nombre", base_sql)
        ).bind(cat_id).fetch_all(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query_as(
            &format!("{} ORDER BY cp.activo DESC, cp.categoria_id, cp.nombre", base_sql)
        ).fetch_all(pool).await.map_err(|e| e.to_string())?
    };
    Ok(rows)
}

#[tauri::command]
async fn create_plato_caja(input: PlatoCajaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO caja_platos (categoria_id, receta_id, nombre, plus, activo, activo_pedido, activo_encargo) VALUES (?, ?, ?, ?, ?, ?, ?)"
    )
    .bind(input.categoria_id).bind(input.receta_id).bind(&input.nombre).bind(input.plus.unwrap_or(0.0)).bind(input.activo.unwrap_or(true)).bind(input.activo_pedido.unwrap_or(true)).bind(input.activo_encargo.unwrap_or(true))
    .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn update_plato_caja(id: i64, input: PlatoCajaInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE caja_platos SET categoria_id = ?, receta_id = ?, nombre = ?, plus = ?, activo = ?, activo_pedido = ?, activo_encargo = ? WHERE id = ?"
    )
    .bind(input.categoria_id).bind(input.receta_id).bind(&input.nombre).bind(input.plus.unwrap_or(0.0)).bind(input.activo.unwrap_or(true)).bind(input.activo_pedido.unwrap_or(true)).bind(input.activo_encargo.unwrap_or(true))
    .bind(id)
    .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_plato_caja(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM caja_platos WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// WHATSAPP PEDIDOS
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WhatsappPedido {
    pub id: i64,
    pub telefono: String,
    pub nombre_cliente: Option<String>,
    pub items: String,
    pub total: f64,
    pub notas: Option<String>,
    pub tipo: String,
    pub estado: String,
    pub motivo_cancelacion: Option<String>,
    pub fecha_entrega: Option<String>,
    pub adelanto_importe: f64,
    pub adelanto_fecha: Option<String>,
    pub created_at: String,
}

#[tauri::command]
async fn get_whatsapp_pedidos(estado: Option<String>) -> Result<Vec<WhatsappPedido>, String> {
    let pool = &db::get_pool();
    let base_sql = "SELECT id, telefono, nombre_cliente, CAST(items AS CHAR) AS items, CAST(total AS DOUBLE) AS total, notas, tipo, estado, motivo_cancelacion, DATE_FORMAT(fecha_entrega, '%Y-%m-%d') AS fecha_entrega, CAST(adelanto_importe AS DOUBLE) AS adelanto_importe, DATE_FORMAT(adelanto_fecha, '%Y-%m-%d') AS adelanto_fecha, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i') AS created_at FROM whatsapp_pedidos";
    let sql = match &estado {
        Some(_) => format!("{} WHERE estado = ? ORDER BY created_at DESC", base_sql),
        None => format!("{} ORDER BY created_at DESC", base_sql),
    };
    let rows = if let Some(ref e) = estado {
        sqlx::query(&sql).bind(e).fetch_all(pool).await.map_err(|e| e.to_string())?
    } else {
        sqlx::query(&sql).fetch_all(pool).await.map_err(|e| e.to_string())?
    };
    let result: Vec<WhatsappPedido> = rows.iter().map(|r| {
        WhatsappPedido {
            id: r.try_get("id").unwrap_or_default(),
            telefono: r.try_get("telefono").unwrap_or_default(),
            nombre_cliente: r.try_get("nombre_cliente").ok().flatten(),
            items: r.try_get("items").unwrap_or_default(),
            total: r.try_get::<f64, _>("total").unwrap_or(0.0),
            notas: r.try_get("notas").ok().flatten(),
            tipo: r.try_get("tipo").unwrap_or("pedido".to_string()),
            estado: r.try_get("estado").unwrap_or("pendiente".to_string()),
            motivo_cancelacion: r.try_get("motivo_cancelacion").ok().flatten(),
            fecha_entrega: r.try_get("fecha_entrega").ok().flatten(),
            adelanto_importe: r.try_get::<f64, _>("adelanto_importe").unwrap_or(0.0),
            adelanto_fecha: r.try_get("adelanto_fecha").ok().flatten(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn delete_whatsapp_pedido(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM whatsapp_pedidos WHERE id = ?")
        .bind(id).execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn update_whatsapp_pedido_estado(id: i64, estado: String, motivo: Option<String>) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("UPDATE whatsapp_pedidos SET estado = ?, motivo_cancelacion = ? WHERE id = ?")
        .bind(&estado).bind(&motivo).bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn get_whatsapp_pedidos_nuevos() -> Result<Vec<WhatsappPedido>, String> {
    let pool = &db::get_pool();
    let rows = sqlx::query(
        "SELECT id, telefono, nombre_cliente, CAST(items AS CHAR) AS items, CAST(total AS DOUBLE) AS total, notas, tipo, estado, motivo_cancelacion, DATE_FORMAT(fecha_entrega, '%Y-%m-%d') AS fecha_entrega, CAST(adelanto_importe AS DOUBLE) AS adelanto_importe, DATE_FORMAT(adelanto_fecha, '%Y-%m-%d') AS adelanto_fecha, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i') AS created_at FROM whatsapp_pedidos WHERE estado = 'pendiente' ORDER BY created_at DESC"
    ).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<WhatsappPedido> = rows.iter().map(|r| {
        WhatsappPedido {
            id: r.try_get("id").unwrap_or_default(),
            telefono: r.try_get("telefono").unwrap_or_default(),
            nombre_cliente: r.try_get("nombre_cliente").ok().flatten(),
            items: r.try_get("items").unwrap_or_default(),
            total: r.try_get::<f64, _>("total").unwrap_or(0.0),
            notas: r.try_get("notas").ok().flatten(),
            tipo: r.try_get("tipo").unwrap_or("pedido".to_string()),
            estado: r.try_get("estado").unwrap_or("pendiente".to_string()),
            motivo_cancelacion: r.try_get("motivo_cancelacion").ok().flatten(),
            fecha_entrega: r.try_get("fecha_entrega").ok().flatten(),
            adelanto_importe: r.try_get::<f64, _>("adelanto_importe").unwrap_or(0.0),
            adelanto_fecha: r.try_get("adelanto_fecha").ok().flatten(),
            created_at: r.try_get("created_at").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[derive(Debug, Deserialize)]
pub struct PedidoManualInput {
    pub telefono: String,
    pub nombre_cliente: Option<String>,
    pub items: Vec<CajaTicketItem>,
    pub total: f64,
    pub notas: Option<String>,
    pub tipo: String,
    pub fecha_entrega: Option<String>,
}

#[tauri::command]
async fn create_whatsapp_pedido_manual(input: PedidoManualInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let items_json = serde_json::to_string(&input.items).map_err(|e| e.to_string())?;
    let result = sqlx::query(
        "INSERT INTO whatsapp_pedidos (telefono, nombre_cliente, items, total, notas, tipo, estado, fecha_entrega) VALUES (?, ?, ?, ?, ?, ?, 'confirmado', ?)"
    )
    .bind(&input.telefono)
    .bind(&input.nombre_cliente)
    .bind(&items_json)
    .bind(input.total)
    .bind(&input.notas)
    .bind(&input.tipo)
    .bind(&input.fecha_entrega)
    .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(result.last_insert_id() as i64)
}

#[tauri::command]
async fn registrar_adelanto_pedido(id: i64, importe: f64, fecha: String) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("UPDATE whatsapp_pedidos SET adelanto_importe = COALESCE(adelanto_importe, 0) + ?, adelanto_fecha = ? WHERE id = ?")
        .bind(importe).bind(&fecha).bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn update_whatsapp_pedido_manual(id: i64, input: PedidoManualInput) -> Result<(), String> {
    let pool = &db::get_pool();
    let items_json = serde_json::to_string(&input.items).map_err(|e| e.to_string())?;
    sqlx::query(
        "UPDATE whatsapp_pedidos SET telefono = ?, nombre_cliente = ?, items = ?, total = ?, notas = ?, tipo = ?, fecha_entrega = ? WHERE id = ?"
    )
    .bind(&input.telefono)
    .bind(&input.nombre_cliente)
    .bind(&items_json)
    .bind(input.total)
    .bind(&input.notas)
    .bind(&input.tipo)
    .bind(&input.fecha_entrega)
    .bind(id)
    .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

// ========================================
// WHATSAPP CHAT
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WhatsappMessage {
    pub id: i64,
    pub telefono: String,
    pub mensaje: String,
    pub direccion: String,
    pub fecha: String,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WhatsappConversation {
    pub telefono: String,
    pub ultima_fecha: String,
    pub total_mensajes: i64,
}

#[tauri::command]
async fn get_whatsapp_conversaciones() -> Result<Vec<WhatsappConversation>, String> {
    let pool = &db::get_pool();
    let rows = sqlx::query(
        "SELECT telefono, DATE_FORMAT(MAX(created_at), '%Y-%m-%d %H:%i') AS ultima_fecha, COUNT(*) AS total_mensajes FROM whatsapp_messages GROUP BY telefono ORDER BY MAX(created_at) DESC"
    ).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<WhatsappConversation> = rows.iter().map(|r| {
        WhatsappConversation {
            telefono: r.try_get("telefono").unwrap_or_default(),
            ultima_fecha: r.try_get("ultima_fecha").unwrap_or_default(),
            total_mensajes: r.try_get("total_mensajes").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn get_whatsapp_messages(telefono: String) -> Result<Vec<WhatsappMessage>, String> {
    let pool = &db::get_pool();
    let rows = sqlx::query(
        "SELECT id, telefono, mensaje, direccion, DATE_FORMAT(created_at, '%Y-%m-%d %H:%i') AS fecha FROM whatsapp_messages WHERE telefono = ? ORDER BY created_at ASC LIMIT 100"
    ).bind(&telefono).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<WhatsappMessage> = rows.iter().map(|r| {
        WhatsappMessage {
            id: r.try_get("id").unwrap_or_default(),
            telefono: r.try_get("telefono").unwrap_or_default(),
            mensaje: r.try_get("mensaje").unwrap_or_default(),
            direccion: r.try_get("direccion").unwrap_or_default(),
            fecha: r.try_get("fecha").unwrap_or_default(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn send_whatsapp_message_manual(telefono: String, mensaje: String) -> Result<(), String> {
    // Enviar al bot en el VPS para que lo envíe por Twilio
    let client = reqwest::Client::new();
    let bot_url = std::env::var("BOT_URL").unwrap_or_else(|_| "http://212.227.39.147:3000".to_string());
    let resp = client.post(format!("{}/send", bot_url))
        .json(&serde_json::json!({ "telefono": telefono, "mensaje": mensaje }))
        .send()
        .await
        .map_err(|e| format!("Error conectando con el bot: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Error del bot: {}", resp.status()));
    }
    Ok(())
}

// ========================================
// PLANIFICACION DE MENU
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PlanificacionSuelto {
    pub id: i64,
    pub fecha: String,
    pub plato_caja_id: i64,
    pub nombre: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PlanificacionDia {
    pub id: i64,
    pub fecha: String,
    pub cerrado: bool,
    pub primero_id: Option<i64>,
    pub segundo_id: Option<i64>,
    pub postre_id: Option<i64>,
    pub precio_base: f64,
    pub observaciones: Option<String>,
    pub sueltos: Vec<PlanificacionSuelto>,
}

#[derive(Debug, Deserialize)]
pub struct PlanificacionDiaInput {
    pub fecha: String,
    pub cerrado: bool,
    pub primero_id: Option<i64>,
    pub segundo_id: Option<i64>,
    pub postre_id: Option<i64>,
    pub precio_base: f64,
    pub observaciones: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ResumenIngrediente {
    pub ingrediente_id: i64,
    pub nombre: Option<String>,
    pub unidad_base: Option<String>,
    pub cantidad_necesaria: f64,
    pub stock: Option<f64>,
    pub falta: f64,
}

fn rango_mes(mes: &str) -> (String, String) {
    let primero = format!("{}-01", mes);
    let partes: Vec<&str> = mes.split('-').collect();
    let anio: i32 = partes.first().and_then(|s| s.parse().ok()).unwrap_or(2026);
    let mes_num: u32 = partes.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let (n_anio, n_mes) = if mes_num >= 12 { (anio + 1, 1) } else { (anio, mes_num + 1) };
    let siguiente = format!("{}-{:02}-01", n_anio, n_mes);
    (primero, siguiente)
}

#[tauri::command]
async fn get_planificacion(mes: String) -> Result<Vec<PlanificacionDia>, String> {
    let pool = &db::get_pool();
    let (desde, hasta) = rango_mes(&mes);

    let filas: Vec<(i64, String, bool, Option<i64>, Option<i64>, Option<i64>, f64, Option<String>)> = sqlx::query_as(
        "SELECT id, DATE_FORMAT(fecha, '%Y-%m-%d') AS fecha, cerrado, primero_id, segundo_id, postre_id, CAST(precio_base AS DOUBLE) AS precio_base, observaciones
         FROM planificacion_dia WHERE fecha >= ? AND fecha < ? ORDER BY fecha"
    ).bind(&desde).bind(&hasta).fetch_all(pool).await.map_err(|e| e.to_string())?;

    let sueltos: Vec<PlanificacionSuelto> = sqlx::query_as(
        "SELECT s.id, DATE_FORMAT(s.fecha, '%Y-%m-%d') AS fecha, s.plato_caja_id, p.nombre
         FROM planificacion_suelto s LEFT JOIN caja_platos p ON p.id = s.plato_caja_id
         WHERE s.fecha >= ? AND s.fecha < ? ORDER BY p.nombre"
    ).bind(&desde).bind(&hasta).fetch_all(pool).await.map_err(|e| e.to_string())?;

    let mut resultado: Vec<PlanificacionDia> = filas.into_iter().map(|f| PlanificacionDia {
        id: f.0, fecha: f.1, cerrado: f.2, primero_id: f.3, segundo_id: f.4,
        postre_id: f.5, precio_base: f.6, observaciones: f.7, sueltos: Vec::new(),
    }).collect();
    for s in sueltos {
        if let Some(d) = resultado.iter_mut().find(|d| d.fecha == s.fecha) {
            d.sueltos.push(s);
        }
    }
    Ok(resultado)
}

#[tauri::command]
async fn save_planificacion_dia(input: PlanificacionDiaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    sqlx::query(
        "INSERT INTO planificacion_dia (fecha, cerrado, primero_id, segundo_id, postre_id, precio_base, observaciones)
         VALUES (?, ?, ?, ?, ?, ?, ?)
         ON DUPLICATE KEY UPDATE cerrado = VALUES(cerrado), primero_id = VALUES(primero_id), segundo_id = VALUES(segundo_id), postre_id = VALUES(postre_id), precio_base = VALUES(precio_base), observaciones = VALUES(observaciones)"
    )
    .bind(&input.fecha).bind(input.cerrado).bind(input.primero_id).bind(input.segundo_id)
    .bind(input.postre_id).bind(input.precio_base).bind(&input.observaciones)
    .execute(pool).await.map_err(|e| e.to_string())?;
    let id: i64 = sqlx::query_scalar("SELECT id FROM planificacion_dia WHERE fecha = ?")
        .bind(&input.fecha).fetch_one(pool).await.map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
async fn add_planificacion_suelto(fecha: String, plato_caja_id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("INSERT IGNORE INTO planificacion_suelto (fecha, plato_caja_id) VALUES (?, ?)")
        .bind(&fecha).bind(plato_caja_id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_planificacion_suelto(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM planificacion_suelto WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn copiar_planificacion_dia(fecha_origen: String, fecha_destino: String) -> Result<(), String> {
    let pool = &db::get_pool();
    let src: Option<(Option<i64>, Option<i64>, Option<i64>, f64)> = sqlx::query_as(
        "SELECT primero_id, segundo_id, postre_id, CAST(precio_base AS DOUBLE) AS precio_base FROM planificacion_dia WHERE fecha = ? AND cerrado = 0"
    ).bind(&fecha_origen).fetch_optional(pool).await.map_err(|e| e.to_string())?;

    if let Some((p, s, po, precio)) = src {
        sqlx::query(
            "INSERT INTO planificacion_dia (fecha, cerrado, primero_id, segundo_id, postre_id, precio_base)
             VALUES (?, 0, ?, ?, ?, ?)
             ON DUPLICATE KEY UPDATE primero_id = VALUES(primero_id), segundo_id = VALUES(segundo_id), postre_id = VALUES(postre_id), precio_base = VALUES(precio_base)"
        )
        .bind(&fecha_destino).bind(p).bind(s).bind(po).bind(precio)
        .execute(pool).await.map_err(|e| e.to_string())?;
    }

    let sueltos: Vec<(i64,)> = sqlx::query_as(
        "SELECT plato_caja_id FROM planificacion_suelto WHERE fecha = ?"
    ).bind(&fecha_origen).fetch_all(pool).await.map_err(|e| e.to_string())?;
    for (plato_id,) in sueltos {
        sqlx::query("INSERT IGNORE INTO planificacion_suelto (fecha, plato_caja_id) VALUES (?, ?)")
            .bind(&fecha_destino).bind(plato_id)
            .execute(pool).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

// Expansión recursiva del escandallo: devuelve (ingrediente_id, cantidad en unidad base)
fn expandir_receta<'a>(
    pool: &'a sqlx::MySqlPool,
    receta_id: i64,
    factor: f64,
    profundidad: i32,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<(i64, f64)>, String>> + Send + 'a>> {
    Box::pin(async move {
        if profundidad > 5 {
            return Ok(Vec::new());
        }
        let filas: Vec<(Option<i64>, Option<i64>, f64, String, f64)> = sqlx::query_as(
            "SELECT ri.ingrediente_id, ri.sub_receta_id, CAST(ri.cantidad AS DOUBLE) AS cantidad, ri.unidad, CAST(ri.merma_porcentaje AS DOUBLE) AS merma
             FROM receta_ingredientes ri WHERE ri.receta_id = ?"
        ).bind(receta_id).fetch_all(pool).await.map_err(|e| e.to_string())?;

        let mut salida: Vec<(i64, f64)> = Vec::new();
        for (ingrediente_id, sub_receta_id, cantidad, unidad, merma) in filas {
            let cantidad_linea = cantidad / (1.0 - merma / 100.0).max(0.01) * factor;
            if let Some(sub_id) = sub_receta_id {
                let porciones_sub: f64 = sqlx::query_scalar::<_, f64>(
                    "SELECT COALESCE(porciones, 1) FROM recetas WHERE id = ?"
                ).bind(sub_id).fetch_one(pool).await.unwrap_or(1.0);
                let sub_factor = cantidad_linea / porciones_sub.max(1.0);
                let sub_lineas = expandir_receta(pool, sub_id, sub_factor, profundidad + 1).await?;
                salida.extend(sub_lineas);
            } else if let Some(iid) = ingrediente_id {
                let unidad_base: Option<String> = sqlx::query_scalar(
                    "SELECT unidad_base FROM ingredientes WHERE id = ?"
                ).bind(iid).fetch_one(pool).await.ok().flatten();
                let destino = unidad_base.as_deref().unwrap_or(&unidad);
                let cantidad_base = convertir_unidad(cantidad_linea, &unidad, destino);
                salida.push((iid, cantidad_base));
            }
        }
        Ok(salida)
    })
}

#[tauri::command]
async fn get_resumen_ingredientes(fecha_desde: String, fecha_hasta: String) -> Result<Vec<ResumenIngrediente>, String> {
    let pool = &db::get_pool();

    // Días planificados no cerrados
    let dias: Vec<(Option<i64>, Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT primero_id, segundo_id, postre_id FROM planificacion_dia
         WHERE fecha BETWEEN ? AND ? AND cerrado = 0"
    ).bind(&fecha_desde).bind(&fecha_hasta).fetch_all(pool).await.map_err(|e| e.to_string())?;

    let sueltos: Vec<(i64,)> = sqlx::query_as(
        "SELECT plato_caja_id FROM planificacion_suelto WHERE fecha BETWEEN ? AND ?"
    ).bind(&fecha_desde).bind(&fecha_hasta).fetch_all(pool).await.map_err(|e| e.to_string())?;

    // Platos → recetas vinculadas
    let mut plato_ids: Vec<i64> = Vec::new();
    for (p, s, po) in &dias {
        plato_ids.extend([*p, *s, *po].into_iter().flatten());
    }
    plato_ids.extend(sueltos.iter().map(|(id,)| *id));
    plato_ids.sort_unstable();
    plato_ids.dedup();

    let mut receta_de_plato: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
    if !plato_ids.is_empty() {
        let ids: String = plato_ids.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        let filas: Vec<(i64, Option<i64>)> = sqlx::query_as(
            &format!("SELECT id, receta_id FROM caja_platos WHERE id IN ({})", ids)
        ).fetch_all(pool).await.map_err(|e| e.to_string())?;
        for (pid, rid) in filas {
            if let Some(r) = rid {
                receta_de_plato.insert(pid, r);
            }
        }
    }

    // Veces que se elabora cada receta en el rango (1 por hueco de menú + 1 por suelto)
    let mut veces: std::collections::HashMap<i64, i64> = std::collections::HashMap::new();
    for (p, s, po) in &dias {
        for pid in [*p, *s, *po].into_iter().flatten() {
            if let Some(rid) = receta_de_plato.get(&pid) {
                *veces.entry(*rid).or_insert(0) += 1;
            }
        }
    }
    for (pid,) in &sueltos {
        if let Some(rid) = receta_de_plato.get(pid) {
            *veces.entry(*rid).or_insert(0) += 1;
        }
    }

    // Sumar ingredientes de todas las elaboraciones
    let mut requerido: std::collections::HashMap<i64, f64> = std::collections::HashMap::new();
    for (rid, n) in &veces {
        let lineas = expandir_receta(pool, *rid, 1.0, 0).await?;
        for (iid, cantidad) in lineas {
            *requerido.entry(iid).or_insert(0.0) += cantidad * (*n as f64);
        }
    }

    if requerido.is_empty() {
        return Ok(Vec::new());
    }

    // Nombres, unidades y stock actual
    let ids: String = requerido.keys().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    let filas: Vec<(i64, Option<String>, Option<String>, Option<f64>)> = sqlx::query_as(
        &format!(
            "SELECT i.id, i.nombre, i.unidad_base,
                    (SELECT CAST(stock_actual AS DOUBLE) FROM inventario inv WHERE inv.ingrediente_id = i.id) AS stock
             FROM ingredientes i WHERE i.id IN ({})", ids
        )
    ).fetch_all(pool).await.map_err(|e| e.to_string())?;

    let mut resultado: Vec<ResumenIngrediente> = filas.into_iter().map(|(id, nombre, unidad_base, stock)| {
        let necesaria = requerido.get(&id).copied().unwrap_or(0.0);
        let stock_val = stock.unwrap_or(0.0);
        ResumenIngrediente {
            ingrediente_id: id,
            nombre,
            unidad_base,
            cantidad_necesaria: (necesaria * 1000.0).round() / 1000.0,
            stock,
            falta: ((necesaria - stock_val).max(0.0) * 1000.0).round() / 1000.0,
        }
    }).collect();
    resultado.sort_by(|a, b| a.nombre.cmp(&b.nombre));
    Ok(resultado)
}

// ========================================
// MENU DEL DIA (compatibilidad con Caja — lee de planificacion_dia)
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct MenuDelDia {
    pub id: i64,
    pub fecha: String,
    pub primero_id: Option<i64>,
    pub segundo_id: Option<i64>,
    pub postre_id: Option<i64>,
    pub precio_base: f64,
}

#[derive(Debug, Deserialize)]
pub struct MenuDelDiaInput {
    pub fecha: String,
    pub primero_id: Option<i64>,
    pub segundo_id: Option<i64>,
    pub postre_id: Option<i64>,
    pub precio_base: f64,
}

#[tauri::command]
async fn get_menu_del_dia(fecha: Option<String>) -> Result<Vec<MenuDelDia>, String> {
    let pool = &db::get_pool();
    let f = fecha.unwrap_or_else(|| {
        let now = chrono::Local::now();
        now.format("%Y-%m-%d").to_string()
    });
    let rows: Vec<MenuDelDia> = sqlx::query_as(
        "SELECT id, DATE_FORMAT(fecha, '%Y-%m-%d') AS fecha, primero_id, segundo_id, postre_id, CAST(precio_base AS DOUBLE) AS precio_base FROM planificacion_dia WHERE fecha = ? AND cerrado = 0"
    ).bind(&f).fetch_all(pool).await.map_err(|e| e.to_string())?;
    Ok(rows)
}

#[tauri::command]
async fn get_menu_del_dia_hoy() -> Result<Option<MenuDelDia>, String> {
    let pool = &db::get_pool();
    let now = chrono::Local::now();
    let f = now.format("%Y-%m-%d").to_string();
    let row: Option<MenuDelDia> = sqlx::query_as(
        "SELECT id, DATE_FORMAT(fecha, '%Y-%m-%d') AS fecha, primero_id, segundo_id, postre_id, CAST(precio_base AS DOUBLE) AS precio_base FROM planificacion_dia WHERE fecha = ? AND cerrado = 0"
    ).bind(&f).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    Ok(row)
}

#[tauri::command]
async fn save_menu_del_dia(input: MenuDelDiaInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    sqlx::query(
        "INSERT INTO planificacion_dia (fecha, cerrado, primero_id, segundo_id, postre_id, precio_base)
         VALUES (?, 0, ?, ?, ?, ?)
         ON DUPLICATE KEY UPDATE primero_id = VALUES(primero_id), segundo_id = VALUES(segundo_id), postre_id = VALUES(postre_id), precio_base = VALUES(precio_base)"
    )
    .bind(&input.fecha).bind(input.primero_id).bind(input.segundo_id).bind(input.postre_id).bind(input.precio_base)
    .execute(pool).await.map_err(|e| e.to_string())?;
    let id: i64 = sqlx::query_scalar("SELECT id FROM planificacion_dia WHERE fecha = ?")
        .bind(&input.fecha).fetch_one(pool).await.map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
async fn delete_menu_del_dia(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    let fecha: Option<String> = sqlx::query_scalar("SELECT DATE_FORMAT(fecha, '%Y-%m-%d') FROM planificacion_dia WHERE id = ?")
        .bind(id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    if let Some(f) = fecha {
        sqlx::query("DELETE FROM planificacion_suelto WHERE fecha = ?").bind(&f)
            .execute(pool).await.map_err(|e| e.to_string())?;
        sqlx::query("DELETE FROM planificacion_dia WHERE id = ?").bind(id)
            .execute(pool).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ========================================
// DESPIECES
// ========================================

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Despiece {
    pub id: i64,
    pub nombre: String,
    pub ingrediente_entrada_id: i64,
    pub ingrediente_entrada_nombre: Option<String>,
    pub cantidad_entrada: f64,
    pub unidad_entrada: String,
    pub notas: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DespieceInput {
    pub nombre: String,
    pub ingrediente_entrada_id: i64,
    pub cantidad_entrada: f64,
    pub unidad_entrada: String,
    pub notas: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct DespieceSalida {
    pub id: i64,
    pub despiece_id: i64,
    pub ingrediente_id: i64,
    pub ingrediente_nombre: Option<String>,
    pub porcentaje: Option<f64>,
    pub cantidad: Option<f64>,
    pub unidad: String,
    pub notas: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DespieceSalidaInput {
    pub ingrediente_id: i64,
    pub porcentaje: Option<f64>,
    pub cantidad: Option<f64>,
    pub unidad: String,
    pub notas: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DespieceCompletoInput {
    pub despiece: DespieceInput,
    pub salidas: Vec<DespieceSalidaInput>,
}

#[tauri::command]
async fn get_despieces() -> Result<Vec<Despiece>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT d.id, d.nombre, d.ingrediente_entrada_id, i.nombre AS ingrediente_entrada_nombre, CAST(d.cantidad_entrada AS DOUBLE) AS cantidad_entrada, d.unidad_entrada, d.notas FROM despieces d LEFT JOIN ingredientes i ON d.ingrediente_entrada_id = i.id ORDER BY d.nombre";
    let rows = sqlx::query(sql).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<Despiece> = rows.iter().map(|r| {
        Despiece {
            id: r.try_get("id").unwrap_or_default(),
            nombre: r.try_get("nombre").unwrap_or_default(),
            ingrediente_entrada_id: r.try_get("ingrediente_entrada_id").unwrap_or_default(),
            ingrediente_entrada_nombre: r.try_get("ingrediente_entrada_nombre").ok().flatten(),
            cantidad_entrada: r.try_get::<f64, _>("cantidad_entrada").unwrap_or(1.0),
            unidad_entrada: r.try_get("unidad_entrada").unwrap_or_default(),
            notas: r.try_get("notas").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn get_despiece_salidas(despiece_id: i64) -> Result<Vec<DespieceSalida>, String> {
    let pool = &db::get_pool();
    let sql = "SELECT ds.id, ds.despiece_id, ds.ingrediente_id, i.nombre AS ingrediente_nombre, CAST(ds.porcentaje AS DOUBLE) AS porcentaje, CAST(ds.cantidad AS DOUBLE) AS cantidad, ds.unidad, ds.notas FROM despiece_salidas ds LEFT JOIN ingredientes i ON ds.ingrediente_id = i.id WHERE ds.despiece_id = ? ORDER BY ds.id";
    let rows = sqlx::query(sql).bind(despiece_id).fetch_all(pool).await.map_err(|e| e.to_string())?;
    let result: Vec<DespieceSalida> = rows.iter().map(|r| {
        DespieceSalida {
            id: r.try_get("id").unwrap_or_default(),
            despiece_id: r.try_get("despiece_id").unwrap_or_default(),
            ingrediente_id: r.try_get("ingrediente_id").unwrap_or_default(),
            ingrediente_nombre: r.try_get("ingrediente_nombre").ok().flatten(),
            porcentaje: r.try_get::<Option<f64>, _>("porcentaje").ok().flatten(),
            cantidad: r.try_get::<Option<f64>, _>("cantidad").ok().flatten(),
            unidad: r.try_get("unidad").unwrap_or_default(),
            notas: r.try_get("notas").ok().flatten(),
        }
    }).collect();
    Ok(result)
}

#[tauri::command]
async fn create_despiece(input: DespieceCompletoInput) -> Result<i64, String> {
    let pool = &db::get_pool();
    let result = sqlx::query(
        "INSERT INTO despieces (nombre, ingrediente_entrada_id, cantidad_entrada, unidad_entrada, notas) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(&input.despiece.nombre)
    .bind(input.despiece.ingrediente_entrada_id)
    .bind(input.despiece.cantidad_entrada)
    .bind(&input.despiece.unidad_entrada)
    .bind(&input.despiece.notas)
    .execute(pool).await.map_err(|e| e.to_string())?;
    let despiece_id = result.last_insert_id() as i64;

    for salida in &input.salidas {
        sqlx::query(
            "INSERT INTO despiece_salidas (despiece_id, ingrediente_id, porcentaje, cantidad, unidad, notas) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(despiece_id)
        .bind(salida.ingrediente_id)
        .bind(salida.porcentaje)
        .bind(salida.cantidad)
        .bind(&salida.unidad)
        .bind(&salida.notas)
        .execute(pool).await.map_err(|e| e.to_string())?;
    }

    Ok(despiece_id)
}

#[tauri::command]
async fn update_despiece(id: i64, input: DespieceCompletoInput) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query(
        "UPDATE despieces SET nombre = ?, ingrediente_entrada_id = ?, cantidad_entrada = ?, unidad_entrada = ?, notas = ? WHERE id = ?"
    )
    .bind(&input.despiece.nombre)
    .bind(input.despiece.ingrediente_entrada_id)
    .bind(input.despiece.cantidad_entrada)
    .bind(&input.despiece.unidad_entrada)
    .bind(&input.despiece.notas)
    .bind(id)
    .execute(pool).await.map_err(|e| e.to_string())?;

    // Delete old salidas and re-insert
    sqlx::query("DELETE FROM despiece_salidas WHERE despiece_id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;

    for salida in &input.salidas {
        sqlx::query(
            "INSERT INTO despiece_salidas (despiece_id, ingrediente_id, porcentaje, cantidad, unidad, notas) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(id)
        .bind(salida.ingrediente_id)
        .bind(salida.porcentaje)
        .bind(salida.cantidad)
        .bind(&salida.unidad)
        .bind(&salida.notas)
        .execute(pool).await.map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
async fn delete_despiece(id: i64) -> Result<(), String> {
    let pool = &db::get_pool();
    sqlx::query("DELETE FROM despiece_salidas WHERE despiece_id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    sqlx::query("DELETE FROM despieces WHERE id = ?").bind(id)
        .execute(pool).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn execute_despiece(despiece_id: i64) -> Result<String, String> {
    let pool = &db::get_pool();

    // Get despiece definition
    let despiece_row = sqlx::query(
        "SELECT id, nombre, ingrediente_entrada_id, CAST(cantidad_entrada AS DOUBLE) AS cantidad_entrada, unidad_entrada FROM despieces WHERE id = ?"
    ).bind(despiece_id).fetch_optional(pool).await.map_err(|e| e.to_string())?
        .ok_or("Despiece no encontrado".to_string())?;

    let nombre_despiece: String = despiece_row.try_get("nombre").map_err(|e| e.to_string())?;
    let ingrediente_entrada_id: i64 = despiece_row.try_get("ingrediente_entrada_id").map_err(|e| e.to_string())?;
    let cantidad_entrada: f64 = despiece_row.try_get::<f64, _>("cantidad_entrada").map_err(|e| e.to_string())?;
    let _unidad_entrada: String = despiece_row.try_get("unidad_entrada").map_err(|e| e.to_string())?;

    // Get input ingredient price for cost distribution
    let precio_row = sqlx::query(
        "SELECT CAST(precio_por_unidad_base AS DOUBLE) FROM ingrediente_precios WHERE ingrediente_id = ? AND es_predeterminado = 1 LIMIT 1"
    ).bind(ingrediente_entrada_id).fetch_optional(pool).await.map_err(|e| e.to_string())?;
    let precio_unitario: f64 = precio_row.and_then(|r| r.try_get::<f64, _>(0).ok()).unwrap_or(0.0);
    let _coste_total = cantidad_entrada * precio_unitario;

    // Get output pieces
    let salidas_rows = sqlx::query(
        "SELECT ds.id, ds.ingrediente_id, CAST(ds.porcentaje AS DOUBLE) AS porcentaje, CAST(ds.cantidad AS DOUBLE) AS cantidad, ds.unidad FROM despiece_salidas ds WHERE ds.despiece_id = ?"
    ).bind(despiece_id).fetch_all(pool).await.map_err(|e| e.to_string())?;

    if salidas_rows.is_empty() {
        return Err("El despiece no tiene salidas definidas".to_string());
    }

    // Calculate output quantities
    let mut _total_porcentaje: f64 = 0.0;
    let mut salidas_calculadas: Vec<(i64, f64, String)> = Vec::new();

    for salida in &salidas_rows {
        let ingrediente_id: i64 = salida.try_get("ingrediente_id").map_err(|e| e.to_string())?;
        let unidad: String = salida.try_get("unidad").map_err(|e| e.to_string())?;
        let cantidad_salida: f64;

        if let Some(pct) = salida.try_get::<Option<f64>, _>("porcentaje").map_err(|e| e.to_string())? {
            // Percentage-based: calculate from input
            let pct_val = pct / 100.0;
            _total_porcentaje += pct;
            // Convert to same unit as input for calculation
            cantidad_salida = cantidad_entrada * pct_val;
        } else if let Some(cant) = salida.try_get::<Option<f64>, _>("cantidad").map_err(|e| e.to_string())? {
            // Fixed amount
            cantidad_salida = cant;
        } else {
            return Err(format!("Salida {} no tiene porcentaje ni cantidad definida", ingrediente_id));
        }

        salidas_calculadas.push((ingrediente_id, cantidad_salida, unidad));
    }

    // Deduct input ingredient from inventory
    let existing_inv: Option<(i64, f64)> = sqlx::query(
        "SELECT id, CAST(stock_actual AS DOUBLE) AS stock_actual FROM inventario WHERE ingrediente_id = ?"
    ).bind(ingrediente_entrada_id).fetch_optional(pool).await.map_err(|e| e.to_string())?
        .map(|r| {
            (r.try_get::<i64, _>("id").unwrap_or(0),
             r.try_get::<f64, _>("stock_actual").unwrap_or(0.0))
        });

    if let Some((inv_id, stock_actual)) = existing_inv {
        let new_stock = (stock_actual - cantidad_entrada).max(0.0);
        sqlx::query("UPDATE inventario SET stock_actual = ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE id = ?")
            .bind(new_stock).bind(inv_id).execute(pool).await.map_err(|e| e.to_string())?;
    } else {
        return Err("No hay stock del ingrediente de entrada en inventario".to_string());
    }

    // Record input movement
    sqlx::query(
        "INSERT INTO inventario_movimientos (ingrediente_id, tipo, cantidad, referencia, notas) VALUES (?, 'salida', ?, ?, ?)"
    ).bind(ingrediente_entrada_id)
     .bind(cantidad_entrada)
     .bind(format!("Despiece #{}", despiece_id))
     .bind(format!("Despiece: {}", nombre_despiece))
     .execute(pool).await.map_err(|e| e.to_string())?;

    // Add output pieces to inventory
    for (ingrediente_id, cantidad_salida, unidad) in &salidas_calculadas {
        let existing_out: Option<(i64, f64)> = sqlx::query(
            "SELECT id, CAST(stock_actual AS DOUBLE) AS stock_actual FROM inventario WHERE ingrediente_id = ?"
        ).bind(ingrediente_id).fetch_optional(pool).await.map_err(|e| e.to_string())?
            .map(|r| {
                (r.try_get::<i64, _>("id").unwrap_or(0),
                 r.try_get::<f64, _>("stock_actual").unwrap_or(0.0))
            });

        if let Some((inv_id, stock_actual)) = existing_out {
            let new_stock = stock_actual + cantidad_salida;
            sqlx::query("UPDATE inventario SET stock_actual = ?, ultima_actualizacion = CURRENT_TIMESTAMP WHERE id = ?")
                .bind(new_stock).bind(inv_id).execute(pool).await.map_err(|e| e.to_string())?;
        } else {
            sqlx::query(
                "INSERT INTO inventario (ingrediente_id, stock_actual, stock_minimo, unidad) VALUES (?, ?, 0, ?)"
            ).bind(ingrediente_id).bind(cantidad_salida).bind(unidad)
             .execute(pool).await.map_err(|e| e.to_string())?;
        }

        // Record output movement
        sqlx::query(
            "INSERT INTO inventario_movimientos (ingrediente_id, tipo, cantidad, referencia, notas) VALUES (?, 'entrada', ?, ?, ?)"
        ).bind(ingrediente_id)
         .bind(cantidad_salida)
         .bind(format!("Despiece #{}", despiece_id))
         .bind(format!("Salida de despiece"))
         .execute(pool).await.map_err(|e| e.to_string())?;
    }

    Ok(format!("Despiece ejecutado: {} → {} salidas", cantidad_entrada, salidas_calculadas.len()))
}

// ========================================
// ========================================
// CAJA REGISTRADORA (CASH DRAWER)
// ========================================

#[tauri::command]
async fn open_cash_drawer(puerto: Option<String>) -> Result<String, String> {
    let port_name = puerto.filter(|p| !p.is_empty()).or_else(|| {
        std::env::var("CASH_DRAWER_PORT").ok()
    }).unwrap_or_else(|| {
        if cfg!(target_os = "linux") { "/dev/ttyUSB0".to_string() } else { "COM4".to_string() }
    });

    let mut port = serialport::new(&port_name, 9600)
        .timeout(std::time::Duration::from_secs(2))
        .open()
        .map_err(|e| format!("No se pudo abrir el puerto {}: {}", port_name, e))?;

    // Comando ESC/POS para abrir caja registradora
    let open_cmd: [u8; 5] = [0x1B, 0x70, 0x00, 0x0F, 0xFF];
    port.write_all(&open_cmd).map_err(|e| format!("Error enviando comando: {}", e))?;
    port.flush().map_err(|e| format!("Error flush: {}", e))?;

    println!("[CashDrawer] Comando enviado a {}", port_name);
    Ok(format!("Caja abierta desde {}", port_name))
}

#[tauri::command]
async fn test_cash_drawer(puerto: Option<String>) -> Result<String, String> {
    let port_name = puerto.unwrap_or_else(|| {
        std::env::var("CASH_DRAWER_PORT").unwrap_or_else(|_| {
            if cfg!(target_os = "linux") { "/dev/ttyUSB0".to_string() } else { "COM4".to_string() }
        })
    });

    let mut port = serialport::new(&port_name, 9600)
        .timeout(std::time::Duration::from_secs(2))
        .open()
        .map_err(|e| format!("No se pudo abrir el puerto {}: {}", port_name, e))?;

    let open_cmd: [u8; 5] = [0x1B, 0x70, 0x00, 0x0F, 0xFF];
    port.write_all(&open_cmd).map_err(|e| format!("Error enviando comando: {}", e))?;
    port.flush().map_err(|e| format!("Error flush: {}", e))?;

    Ok(format!("✓ Conexión exitosa con {}", port_name))
}

#[tauri::command]
async fn list_serial_ports() -> Result<Vec<String>, String> {
    let ports = serialport::available_ports().map_err(|e| format!("Error listando puertos: {}", e))?;
    let names: Vec<String> = ports.iter().map(|p| p.port_name.clone()).collect();
    Ok(names)
}

fn find_printer_port() -> Option<String> {
    let ports = serialport::available_ports().ok()?;
    // Buscar puertos que parezcan impresoras térmicas o USB serial
    for port in &ports {
        let name = &port.port_name;
        let desc = match &port.port_type {
            serialport::SerialPortType::UsbPort(info) => {
                format!("{} {}", info.product.as_deref().unwrap_or(""), info.manufacturer.as_deref().unwrap_or(""))
            }
            _ => String::new(),
        };
        let combined = format!("{} {}", name, desc).to_lowercase();
        if combined.contains("printer") || combined.contains("thermal") || combined.contains("pos") || combined.contains("pm-246") {
            return Some(name.clone());
        }
    }
    // Si no encuentra nada específico, devolver el primer puerto USB
    for port in &ports {
        if let serialport::SerialPortType::UsbPort(_) = &port.port_type {
            return Some(port.port_name.clone());
        }
    }
    None
}

// ========================================
// IMPRESORA TÉRMICA — Windows Printing System
// ========================================

#[derive(Debug, Deserialize)]
pub struct TicketPrintData {
    pub fecha: String,
    pub hora: String,
    pub total: f64,
    pub items: Vec<TicketPrintItem>,
    pub metodo_pago: Option<String>,
    pub notas: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TicketPrintItem {
    pub descripcion: String,
    pub cantidad: i64,
    pub precio_unitario: f64,
    pub subtotal: f64,
}

#[tauri::command]
async fn list_system_printers() -> Result<Vec<String>, String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let output = std::process::Command::new("powershell")
            .args(["-Command", "Get-Printer | Select-Object -ExpandProperty Name"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let printers: Vec<String> = stdout.lines().filter(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()).collect();
        Ok(printers)
    }
    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("lpstat")
            .args(["-a"])
            .output()
            .map_err(|e| e.to_string())?;
        let stdout = String::from_utf8_lossy(&output.stdout);
        let printers: Vec<String> = stdout.lines()
            .filter(|l| l.starts_with("printer"))
            .filter_map(|l| l.split_whitespace().nth(1))
            .map(|s| s.trim_end_matches(':').to_string())
            .collect();
        Ok(printers)
    }
}

#[tauri::command]
async fn print_ticket_system(data: TicketPrintData, printer_name: String) -> Result<String, String> {
    // Generar texto del ticket
    let mut ticket_text = String::new();
    ticket_text.push_str("         CON SAZON\n");
    ticket_text.push_str("     Casa de Comidas\n\n");
    ticket_text.push_str(&format!("Fecha: {}\n", data.fecha));
    ticket_text.push_str(&format!("Hora: {}\n", data.hora));
    ticket_text.push_str("--------------------------------\n");
    for item in &data.items {
        ticket_text.push_str(&format!("{}\n", item.descripcion));
        ticket_text.push_str(&format!("  {} x {:.2} = {:.2} EUR\n", item.cantidad, item.precio_unitario, item.subtotal));
    }
    ticket_text.push_str("--------------------------------\n");
    ticket_text.push_str(&format!("TOTAL: {:.2} EUR\n", data.total));
    if let Some(mp) = &data.metodo_pago {
        ticket_text.push_str(&format!("Pago: {}\n", mp));
    }
    ticket_text.push_str("\nGracias por su visita\n\n\n");

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        // Guardar en archivo temporal
        let tmp_path = std::env::temp_dir().join("con_sazon_ticket.txt");
        std::fs::write(&tmp_path, &ticket_text).map_err(|e| e.to_string())?;

        // Imprimir usando PowerShell
        let escaped_path = tmp_path.to_string_lossy().replace('\'', "''");
        let escaped_printer = printer_name.replace('\'', "''");
        let ps_script = format!(
            "Get-Content -Path '{}' | Out-Printer -Name '{}'",
            escaped_path, escaped_printer
        );
        let output = std::process::Command::new("powershell")
            .args(["-Command", &ps_script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;

        // Limpiar archivo temporal
        let _ = std::fs::remove_file(&tmp_path);

        if output.status.success() {
            Ok(format!("✓ Ticket enviado a {}", printer_name))
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("Error imprimiendo: {}", stderr))
        }
    }
    #[cfg(target_os = "linux")]
    {
        let tmp_path = std::env::temp_dir().join("con_sazon_ticket.txt");
        std::fs::write(&tmp_path, &ticket_text).map_err(|e| e.to_string())?;
        let output = std::process::Command::new("lp")
            .args(["-d", &printer_name, tmp_path.to_str().unwrap_or("")])
            .output()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&tmp_path);
        if output.status.success() {
            Ok(format!("✓ Ticket enviado a {}", printer_name))
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("Error imprimiendo: {}", stderr))
        }
    }
}

#[tauri::command]
async fn test_thermal_printer(puerto: Option<String>) -> Result<String, String> {
    let printers = list_system_printers().await?;
    if printers.is_empty() {
        return Err("No se encontraron impresoras instaladas en el sistema".to_string());
    }
    let printer_name = puerto.unwrap_or_else(|| printers[0].clone());
    let test_data = TicketPrintData {
        fecha: chrono::Local::now().format("%Y-%m-%d").to_string(),
        hora: chrono::Local::now().format("%H:%M:%S").to_string(),
        total: 0.0,
        items: vec![TicketPrintItem {
            descripcion: "TEST DE IMPRESIÓN".to_string(),
            cantidad: 1,
            precio_unitario: 0.0,
            subtotal: 0.0,
        }],
        metodo_pago: Some("test".to_string()),
        notas: Some("Impresión de prueba".to_string()),
    };
    print_ticket_system(test_data, printer_name).await
}

// ========================================
// INICIO
// ========================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let config_dir = app.path().app_config_dir().expect("Failed to get app config dir");
            std::fs::create_dir_all(&config_dir).ok();
            db::init_config_path(config_dir);
            tauri::async_runtime::spawn(async {
                // Reintentar conexión hasta 3 veces
                for attempt in 1..=3 {
                    match db::init_db().await {
                        Ok(()) => {
                            println!("Database connected successfully on attempt {}", attempt);
                            break;
                        }
                        Err(e) => {
                            eprintln!("Attempt {}/3 - Error connecting to database: {}", attempt, e);
                            if attempt < 3 {
                                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                            }
                        }
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_proveedores,
            create_proveedor,
            update_proveedor,
            delete_proveedor,
            get_ingredientes,
            create_ingrediente,
            update_ingrediente,
            delete_ingrediente,
            get_recetas,
            create_receta,
            update_receta,
            delete_receta,
            update_receta_completa,
            get_receta_ingredientes,
            add_receta_ingrediente,
            delete_receta_ingrediente,
            update_receta_ingrediente,
            get_recetas_base,
            get_receta_alergenos,
            get_receta_coste,
            get_menus,
            create_menu,
            update_menu,
            delete_menu,
            get_menu_recetas,
            add_menu_receta,
            delete_menu_receta,
            get_menu_alergenos,
            get_albaranes,
            get_albaran,
            create_albaran,
            update_albaran,
            delete_albaran,
            get_albaran_detalles,
            add_albaran_detalle,
            delete_albaran_detalle,
            procesar_albaran,
            leer_documento_albaran,
            get_inventario,
            upsert_inventario,
            delete_inventario,
            get_inventario_movimientos,
            add_inventario_movimiento,
            delete_inventario_movimiento,
            get_dashboard_data,
            get_guarniciones,
            create_guarnicion,
            update_guarnicion,
            delete_guarnicion,
            get_guarnicion_ingredientes,
            add_guarnicion_ingrediente,
            delete_guarnicion_ingrediente,
            get_receta_guarniciones,
            add_receta_guarnicion,
            delete_receta_guarnicion,
            get_guarnicion_coste,
            get_fichas_tecnicas,
            get_ficha_tecnica,
            create_ficha_tecnica,
            update_ficha_tecnica,
            delete_ficha_tecnica,
            get_fichas_receta,
            create_ficha_receta,
            update_ficha_receta,
            delete_ficha_receta,
            get_ventas,
            import_ventas,
            delete_venta,
            get_ventas_por_plato,
            get_menu_engineering,
            get_contabilidad,
            get_recetas_base,
            get_db_configs,
            add_db_config,
            update_db_config,
            delete_db_config,
            set_active_db,
            test_db_connection,
            activate_and_switch_db,
            get_lotes,
            rellenar_detalle_desde_receta,
            create_lote,
            update_lote,
            delete_lote,
            generar_numero_lote,
            get_lotes_proximos_caducar,
            get_produccion,
            create_produccion,
            delete_produccion,
            get_produccion_detalles,
            generar_lote_produccion,
            get_produccion_hoy,
            get_etiqueta_data,
            get_printers,
            print_pdf_file,
            get_caja_categorias,
            create_categoria_caja,
            update_categoria_caja,
            delete_categoria_caja,
            get_caja_tickets,
            get_caja_tickets_con_ventas,
            create_caja_ticket,
            delete_caja_ticket,
            get_caja_resumen,
            get_platos_caja,
            get_platos_caja_todos,
            create_plato_caja,
            update_plato_caja,
            delete_plato_caja,
            get_whatsapp_pedidos,
            update_whatsapp_pedido_estado,
            get_whatsapp_pedidos_nuevos,
            create_whatsapp_pedido_manual,
            update_whatsapp_pedido_manual,
            registrar_adelanto_pedido,
            delete_whatsapp_pedido,
            get_whatsapp_conversaciones,
            get_whatsapp_messages,
            send_whatsapp_message_manual,
            get_menu_del_dia,
            get_menu_del_dia_hoy,
            save_menu_del_dia,
            delete_menu_del_dia,
            get_planificacion,
            save_planificacion_dia,
            add_planificacion_suelto,
            delete_planificacion_suelto,
            copiar_planificacion_dia,
            get_resumen_ingredientes,
            get_recetas_basic,
            get_despieces,
            get_despiece_salidas,
            create_despiece,
            update_despiece,
            delete_despiece,
            execute_despiece,
            open_cash_drawer,
            test_cash_drawer,
            list_serial_ports,
            list_system_printers,
            print_ticket_system,
            test_thermal_printer,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
