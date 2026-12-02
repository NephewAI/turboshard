import { toSlug } from "@orbit/core";
import pg from "pg";

/** Stores a launch under its slug and returns the slug. */
export async function saveLaunch(pool: pg.Pool, name: string): Promise<string> {
  const slug = toSlug(name);
  await pool.query("create table if not exists launches (slug text primary key, name text)");
  await pool.query("insert into launches values ($1, $2) on conflict (slug) do nothing", [
    slug,
    name,
  ]);
  return slug;
}

/** The slugs of every stored launch, in order. */
export async function listLaunches(pool: pg.Pool): Promise<string[]> {
  const found = await pool.query<{ slug: string }>("select slug from launches order by slug");
  return found.rows.map((row) => row.slug);
}
