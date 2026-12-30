use serde_json::{Map, Value};
use sqlx::PgPool;

#[derive(sqlx::FromRow)]
struct SectionRow {
    namespace: String,
    payload: Value,
}

pub fn deep_merge(base: &mut Value, override_val: Value) {
    match (base, override_val) {
        (Value::Object(base_map), Value::Object(override_map)) => {
            for (k, v) in override_map {
                deep_merge(base_map.entry(k).or_insert(Value::Null), v);
            }
        }
        (Value::Array(base_list), Value::Array(override_list)) => {
            let key = ["id", "href"].into_iter().find(|&k| {
                base_list
                    .iter()
                    .chain(override_list.iter())
                    .any(|item| item.as_object().is_some_and(|obj| obj.contains_key(k)))
            });

            if let Some(key) = key {
                for override_item in override_list {
                    let matched = override_item
                        .as_object()
                        .and_then(|obj| obj.get(key))
                        .and_then(|id_val| {
                            base_list.iter_mut().find(|b| {
                                b.as_object().and_then(|b_obj| b_obj.get(key)) == Some(id_val)
                            })
                        });

                    if let Some(base_item) = matched {
                        deep_merge(base_item, override_item);
                    } else {
                        base_list.push(override_item);
                    }
                }
            } else {
                *base_list = override_list;
            }
        }
        (base_slot, override_val) => {
            *base_slot = override_val;
        }
    }
}

pub async fn find_by_namespaces(
    pool: &PgPool,
    target_lang: Option<&str>,
    namespaces: &[&str],
) -> Result<Value, sqlx::Error> {
    let rows = sqlx::query_as::<_, SectionRow>(
        r#"
        WITH default_locale AS (
            SELECT code FROM locales WHERE is_default = TRUE LIMIT 1
        ),
        chain AS (
            SELECT code::text AS code, 1 AS priority FROM default_locale
            UNION ALL
            SELECT intl::text AS code, 2 AS priority FROM locales WHERE code = $1
            UNION ALL
            SELECT $1::text AS code, 3 AS priority
        ),
        ordered_chain AS (
            SELECT code, MAX(priority) AS priority
            FROM chain
            WHERE code IS NOT NULL
            GROUP BY code
        )
        SELECT t.namespace, t.payload
        FROM translations t
        JOIN ordered_chain c ON c.code = t.locale_code
        WHERE t.namespace = ANY($2)
        ORDER BY t.namespace ASC, c.priority ASC
        "#,
    )
    .bind(target_lang)
    .bind(namespaces)
    .fetch_all(pool)
    .await?;

    let mut result = Map::new();

    for row in rows {
        let entry = result
            .entry(row.namespace)
            .or_insert_with(|| Value::Object(Map::new()));
        deep_merge(entry, row.payload);
    }

    Ok(Value::Object(result))
}