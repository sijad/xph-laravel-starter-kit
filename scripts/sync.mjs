// Copies shared/ into each template, and lists the template's files in its template.json.
// With --check, only tells whether that would change anything.
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const targets = {
    php: 'resources/views/xph',
    go: 'resources/xph',
    rust: 'resources/xph',
};
// The one file that is different in each language.
const own = ['laravel.js'];

const list = (directory) =>
    existsSync(directory)
        ? readdirSync(directory, { recursive: true, withFileTypes: true })
              .filter((entry) => entry.isFile() && entry.name !== '.DS_Store')
              .map((entry) => relative(directory, join(entry.parentPath, entry.name)))
              .sort()
        : [];

/** Bring the templates up to date, and return the files that were not. */
export function sync({ check = false } = {}) {
    const changed = [];
    const write = (path, content) => {
        if (existsSync(path) && readFileSync(path, 'utf8') === content) return;
        changed.push(relative(root, path));
        if (check) return;
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, content);
    };
    const shared = list(join(root, 'shared'));
    for (const [language, views] of Object.entries(targets)) {
        const template = join(root, 'templates', language);
        for (const file of shared) write(join(template, views, file), readFileSync(join(root, 'shared', file), 'utf8'));
        for (const file of list(join(template, views))) {
            if (shared.includes(file) || own.includes(file)) continue;
            changed.push(relative(root, join(template, views, file)));
            if (!check) rmSync(join(template, views, file));
        }
        const manifest = JSON.parse(readFileSync(join(template, 'template.json'), 'utf8'));
        const files = new Set(list(template));
        for (const file of shared) files.add(join(views, file));
        files.delete('template.json');
        manifest.files = [...files].sort();
        write(join(template, 'template.json'), JSON.stringify(manifest, null, 2) + '\n');
    }
    return changed;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
    const check = process.argv.includes('--check');
    const changed = sync({ check });
    for (const file of changed) console.log(`${check ? 'outdated' : 'updated'}  ${file}`);
    if (check && changed.length) process.exitCode = 1;
}
