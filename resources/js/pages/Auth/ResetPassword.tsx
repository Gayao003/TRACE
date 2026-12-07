import type React from 'react';
import { Link, useForm } from '@inertiajs/react';
import { AlertCircle, ArrowRight, Lock, Mail } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

interface ResetPasswordProps {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: ResetPasswordProps) {
    const form = useForm({
        token,
        email,
        password: '',
        password_confirmation: '',
    });

    const firstError = Object.values(form.errors)[0];

    const handleSubmit = (e: React.FormEvent) => {
        e.preventDefault();
        form.post('/reset-password');
    };

    return (
        <div className="min-h-screen w-full flex items-center justify-center bg-slate-50 p-6 font-sans">
            <div className="w-full max-w-md space-y-5 bg-white p-8 rounded-2xl border border-slate-200 shadow-card">
                <div className="flex flex-col items-center text-center space-y-2">
                    <img src="/trace-logo.png" alt="TRACE" className="h-11 w-auto object-contain mb-1" />
                    <h2 className="text-2xl font-extrabold tracking-tight text-slate-900">Set New Password</h2>
                    <p className="text-xs text-slate-500">Choose a new password for your TRACE operator account.</p>
                </div>

                {firstError && (
                    <div className="flex items-start gap-2.5 p-3 rounded-xl bg-red-50 border border-red-200 text-xs text-red-700">
                        <AlertCircle className="h-4 w-4 shrink-0 mt-0.5" />
                        <span>{firstError}</span>
                    </div>
                )}

                <form onSubmit={handleSubmit} className="space-y-3">
                    <div>
                        <label className="block text-[11px] font-semibold text-slate-500 mb-1">Email Address</label>
                        <Input
                            type="email"
                            icon={<Mail className="h-4 w-4" />}
                            value={form.data.email}
                            onChange={(e) => form.setData('email', e.target.value)}
                            autoComplete="username"
                            readOnly
                            required
                        />
                    </div>

                    <div>
                        <label className="block text-[11px] font-semibold text-slate-500 mb-1">New Password</label>
                        <Input
                            type="password"
                            icon={<Lock className="h-4 w-4" />}
                            value={form.data.password}
                            onChange={(e) => form.setData('password', e.target.value)}
                            placeholder="Minimum 8 characters"
                            required
                        />
                    </div>

                    <div>
                        <label className="block text-[11px] font-semibold text-slate-500 mb-1">Confirm Password</label>
                        <Input
                            type="password"
                            icon={<Lock className="h-4 w-4" />}
                            value={form.data.password_confirmation}
                            onChange={(e) => form.setData('password_confirmation', e.target.value)}
                            placeholder="Repeat password"
                            required
                        />
                    </div>

                    <Button
                        type="submit"
                        variant="primary"
                        size="lg"
                        isLoading={form.processing}
                        className="w-full justify-center font-bold"
                    >
                        <span>Reset Password</span>
                        <ArrowRight className="h-4 w-4" />
                    </Button>
                </form>

                <div className="text-center text-xs text-slate-500">
                    <Link href="/login" className="font-bold text-[#0E4DA4] hover:underline">
                        Back to Sign in
                    </Link>
                </div>
            </div>
        </div>
    );
}
