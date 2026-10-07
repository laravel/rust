import '../css/app.css';
import { createInertiaApp } from '@inertiajs/react';

void createInertiaApp({
    title: (title) => (title ? `${title} · Laravel` : 'Laravel'),
    progress: {
        color: '#F53003',
    },
});
