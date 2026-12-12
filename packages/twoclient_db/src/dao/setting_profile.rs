use sqlx::SqlitePool;

use crate::DbError;
use crate::error::DbResult;
use crate::models::SettingProfileRow;

const GLOBAL_PROFILE_NAME: &str = "Global";

pub fn is_reserved_global_name(name: &str) -> bool {
    name == GLOBAL_PROFILE_NAME
}

// Runtime queries (not query_as!) so adding a column needs no sqlx-cli
// offline-cache regeneration; .sqlx stays valid for every other query.
// Literal SQL (no format!) because sqlx requires its audit feature for
// dynamic strings.
pub async fn list_all(pool: &SqlitePool) -> DbResult<Vec<SettingProfileRow>> {
    let rows = sqlx::query_as::<_, SettingProfileRow>(
        "SELECT name, java_path, resolution, force_fullscreen, mem_max, launch_args, game_args, launch_env, hook_pre, hook_wrapper, hook_post, os_extra, browser_update_mode, copy_mod_files, performance FROM setting_profiles ORDER BY name ASC",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn get_by_name(pool: &SqlitePool, name: &str) -> DbResult<Option<SettingProfileRow>> {
    let row = sqlx::query_as::<_, SettingProfileRow>(
        "SELECT name, java_path, resolution, force_fullscreen, mem_max, launch_args, game_args, launch_env, hook_pre, hook_wrapper, hook_post, os_extra, browser_update_mode, copy_mod_files, performance FROM setting_profiles WHERE name = ?",
    )
    .bind(name)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

pub async fn upsert(
    pool: &SqlitePool,
    row: &SettingProfileRow,
) -> Result<SettingProfileRow, DbError> {
    if row.name.is_empty() || is_reserved_global_name(&row.name) {
        return Err(DbError::InvalidValue {
            field: "name".into(),
            value: row.name.clone(),
        });
    }

    sqlx::query_as::<_, SettingProfileRow>(
        "INSERT INTO setting_profiles (name, java_path, resolution, force_fullscreen, mem_max, launch_args, game_args, launch_env, hook_pre, hook_wrapper, hook_post, os_extra, browser_update_mode, copy_mod_files, performance) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(name) DO UPDATE SET java_path = excluded.java_path, resolution = excluded.resolution, force_fullscreen = excluded.force_fullscreen, mem_max = excluded.mem_max, launch_args = excluded.launch_args, game_args = excluded.game_args, launch_env = excluded.launch_env, hook_pre = excluded.hook_pre, hook_wrapper = excluded.hook_wrapper, hook_post = excluded.hook_post, os_extra = excluded.os_extra, browser_update_mode = excluded.browser_update_mode, copy_mod_files = excluded.copy_mod_files, performance = excluded.performance RETURNING name, java_path, resolution, force_fullscreen, mem_max, launch_args, game_args, launch_env, hook_pre, hook_wrapper, hook_post, os_extra, browser_update_mode, copy_mod_files, performance",
    )
    .bind(&row.name)
    .bind(&row.java_path)
    .bind(&row.resolution)
    .bind(row.force_fullscreen)
    .bind(row.mem_max)
    .bind(&row.launch_args)
    .bind(&row.game_args)
    .bind(&row.launch_env)
    .bind(&row.hook_pre)
    .bind(&row.hook_wrapper)
    .bind(&row.hook_post)
    .bind(&row.os_extra)
    .bind(&row.browser_update_mode)
    .bind(row.copy_mod_files)
    .bind(&row.performance)
    .fetch_one(pool)
    .await
    .map_err(Into::into)
}

pub async fn delete_by_name(pool: &SqlitePool, name: &str) -> Result<(), DbError> {
    let result = sqlx::query!("DELETE FROM setting_profiles WHERE name = ?", name)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(DbError::NotFound);
    }

    Ok(())
}
