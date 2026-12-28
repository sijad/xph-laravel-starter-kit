// node scripts/add.mjs <application>: adds the starter kit to a Laravel application.
import { resolve } from 'node:path';
import { add, languageOf } from './application.mjs';

const path = process.argv[2];
if (!path) {
    console.error('Usage: npm run add <application>');
    process.exit(1);
}
const app = resolve(process.env.INIT_CWD ?? '.', path);
const language = languageOf(app);
await add(app);
console.log(`Added the starter kit to ${app}. Next:

  ${language === 'php' ? 'php artisan migrate' : 'laravel migrate'}
  ${language === 'php' ? 'composer run dev' : 'laravel dev'}   # then open /register`);
