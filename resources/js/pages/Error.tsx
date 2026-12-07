import { Link } from '@inertiajs/react';
import { AlertTriangle, ArrowLeft } from 'lucide-react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <div className="min-h-screen flex items-center justify-center bg-slate-50 px-6 text-slate-900 font-sans">
            <div className="max-w-md w-full bg-white rounded-2xl border border-slate-200 shadow-card p-8 text-center space-y-4">
                <div className="inline-flex p-3 rounded-2xl bg-red-50 text-red-600 border border-red-100">
                    <AlertTriangle className="h-7 w-7" />
                </div>
                <div className="space-y-1">
                    <div className="text-3xl font-extrabold font-mono text-[#0E4DA4]">{error.status}</div>
                    <p className="text-sm font-medium text-slate-600">{error.message}</p>
                </div>
                <div className="pt-2">
                    <Link
                        href="/dashboard"
                        className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-[#0E4DA4] hover:bg-[#09397D] text-white text-xs font-bold transition-colors"
                    >
                        <ArrowLeft className="h-3.5 w-3.5" />
                        <span>Return to Dashboard</span>
                    </Link>
                </div>
            </div>
        </div>
    );
}
