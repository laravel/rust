import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    title: (title) => (title ? `${title} · Laravel` : 'Laravel'),
    progress: {
        color: '#F53003',
    },
});

// After the server restarts with new code, fetch fresh props rather than reloading the page.
if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
