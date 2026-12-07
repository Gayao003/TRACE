import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { ToastProvider } from '@/components/ui/toast';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#0E4DA4',
    },
    withApp: (app) => <ToastProvider>{app}</ToastProvider>,
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
