import type React from 'react';
import { useEffect, useState } from 'react';
import { router, usePage } from '@inertiajs/react';
import { useToast } from '@/components/ui/toast';
import type { MasterLovConfig, SharedPageProps } from '@/types/trace';
import { Header } from './Header';
import { Sidebar } from './Sidebar';

interface TraceLayoutProps {
    children: React.ReactNode;
    selectedStation?: string;
}

export const TraceLayout: React.FC<TraceLayoutProps> = ({ children, selectedStation = 'All Stations' }) => {
    const [mobileSidebarOpen, setMobileSidebarOpen] = useState(false);
    const { props, flash, url } = usePage<SharedPageProps>();
    const { toast } = useToast();

    const lovs: MasterLovConfig = props.lovs || {
        stations: ['VLX-AG1', 'VLX-AG2'],
        shifts: ['1ST SHIFT', '2ND SHIFT', '3RD SHIFT'],
        sources: ['Cash Sale', 'Prepayment', 'Credit Payment', 'Rental Payment', 'Utilities Payment', 'Others'],
        depositTypes: ['Cash', 'Cheque'],
        purposes: ['Prepayment', 'Credit Payment', 'Rental Payment', 'Utilities Payment', 'CWT', 'Others'],
        paymentTypes: ['Cash', 'Check', 'Credit Card', 'Debit Card', 'Paymaya', 'Gcash'],
        products: ['Fuel : Diesel', 'Fuel : Premium', 'Fuel : Regular'],
        readingTypes: ['Opening', 'Closing', 'Mid-Shift', 'Calibration'],
        creditCustomers: [],
    };

    useEffect(() => {
        if (typeof flash?.toast === 'string' && flash.toast.length > 0) {
            toast(flash.toast, 'success');
        }
    }, [flash?.toast, toast]);

    const handleSelectStation = (station: string) => {
        const pathname = url.split('?')[0];
        router.get(pathname, station === 'All Stations' ? {} : { station }, {
            preserveState: true,
            preserveScroll: true,
        });
    };

    return (
        <div className="flex h-screen w-screen overflow-hidden bg-slate-50 text-slate-900 font-sans">
            {/* Desktop Sidebar */}
            <div className="hidden lg:flex">
                <Sidebar />
            </div>

            {/* Mobile Sidebar Overlay */}
            {mobileSidebarOpen && (
                <div className="fixed inset-0 z-50 flex lg:hidden">
                    <div
                        className="fixed inset-0 bg-slate-900/40 backdrop-blur-xs"
                        onClick={() => setMobileSidebarOpen(false)}
                    />
                    <div className="relative z-10 flex">
                        <Sidebar onCloseMobile={() => setMobileSidebarOpen(false)} />
                    </div>
                </div>
            )}

            {/* Main Content Area */}
            <div className="flex-1 flex flex-col min-w-0 overflow-hidden transition-all duration-300">
                <Header
                    onOpenMobileSidebar={() => setMobileSidebarOpen(true)}
                    selectedStation={selectedStation}
                    onSelectStation={handleSelectStation}
                    stations={lovs.stations}
                />

                <main className="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8 bg-slate-50">{children}</main>
            </div>
        </div>
    );
};
