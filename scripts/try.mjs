// node scripts/try.mjs [php] [go] [rust]: creates apps/<language> on SQLite, adds the starter kit, and runs
// its tests. All three by default, at the same time. APPS=<directory> creates them somewhere else.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { add, languages, root, run } from './application.mjs';
import { sync } from './sync.mjs';

const chosen = process.argv.slice(2);
const unknown = chosen.filter((language) => !languages.includes(language));
if (unknown.length) {
    console.error(`Unknown: ${unknown.join(', ')}. Choose from ${languages.join(', ')}.`);
    process.exit(1);
}
const apps = resolve(process.env.APPS ?? join(root, 'apps'));
const todo = (chosen.length ? chosen : languages).filter((language) => {
    if (!existsSync(join(apps, language))) return true;
    console.log(`${join(apps, language)} exists already. Delete it to create it again.`);
    return false;
});

const flags = {
    php: ['--php', '--no-authentication', '--database', 'sqlite', '--phpunit', '--npm', '--no-boost'],
    go: ['--go'],
    rust: ['--rust'],
};
const test = {
    php: ['php', 'artisan', 'test'],
    go: ['go', 'test', './...'],
    rust: ['cargo', 'test'],
};

function edit(app, file, ...changes) {
    const path = join(app, file);
    let text = readFileSync(path, 'utf8');
    for (const [from, to] of changes) {
        if (!text.includes(from)) throw new Error(`${path} has no ${from}`);
        text = text.replaceAll(from, to);
    }
    writeFileSync(path, text);
}

/** New Go and Rust applications use PostgreSQL. */
function useSqlite(app, language) {
    const url = 'DATABASE_URL=postgres://postgres@127.0.0.1/laravel';
    if (language === 'go') {
        edit(app, '.env', [url, 'DATABASE_URL=sqlite:storage/database.sqlite']);
        edit(app, 'bootstrap/app.go', ['db/postgres"', 'db/sqlite"'], ['postgres.Driver', 'sqlite.Driver']);
    }
    if (language === 'rust') {
        edit(
            app,
            '.env',
            [url, 'DATABASE_URL=sqlite://storage/database.sqlite?mode=rwc'],
            ['DB_CONNECTION=postgres', 'DB_CONNECTION=sqlite'],
        );
        edit(app, 'Cargo.toml', ['database-postgres', 'database-sqlite']);
    }
}

async function create(language) {
    const app = join(apps, language);
    const step = (text) => console.log(`${language}: ${text}`);
    step('creating the application');
    await run(apps, 'laravel', 'new', language, ...flags[language]);
    useSqlite(app, language);
    step('adding the starter kit');
    await add(app);
    await run(app, 'laravel', 'migrate');
    step('running the tests');
    const output = await run(app, ...test[language]);
    step(`passed\n${output.trim().split('\n').slice(-4).join('\n')}`);
}

if (todo.length) {
    mkdirSync(apps, { recursive: true });
    sync();
    const results = await Promise.allSettled(todo.map(create));
    for (const result of results)
        if (result.status === 'rejected') {
            console.error(result.reason.message);
            process.exitCode = 1;
        }
}
