import type React from 'react';
import { useMemo, useState } from 'react';
import { router, usePage } from '@inertiajs/react';
import { Database, Plus, RotateCcw, Search, Trash2 } from 'lucide-react';
import { ConfirmationModal } from '@/components/ConfirmationModal';
import { PageHeader } from '@/components/PageShell';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useToast } from '@/components/ui/toast';
import { TraceLayout } from '@/layouts/TraceLayout';
import type { MasterLovConfig, SharedPageProps } from '@/types/trace';

type LovKey = keyof MasterLovConfig;

const CATEGORIES: { key: LovKey; dbCategory: string; label: string }[] = [
    { key: 'stations', dbCategory: 'stations', label: 'Station IDs' },
    { key: 'creditCustomers', dbCategory: 'credit_customers', label: 'Credit Customers' },
    { key: 'shifts', dbCategory: 'shifts', label: 'Shift Codes' },
    { key: 'sources', dbCategory: 'sources', label: 'Deposit Sources' },
    { key: 'depositTypes', dbCategory: 'deposit_types', label: 'Deposit Types' },
    { key: 'purposes', dbCategory: 'purposes', label: 'Collection Purposes' },
    { key: 'paymentTypes', dbCategory: 'payment_types', label: 'Payment Types' },
    { key: 'products', dbCategory: 'products', label: 'Fuel Products' },
    { key: 'readingTypes', dbCategory: 'reading_types', label: 'Reading Types' },
];

export default function MasterDataIndex() {
    const { props } = usePage<SharedPageProps>();
    const lovs = props.lovs!;
    const { toast } = useToast();

    const [activeKey, setActiveKey] = useState<LovKey>('stations');
    const [search, setSearch] = useState('');
    const [newItem, setNewItem] = useState('');
    const [itemToDelete, setItemToDelete] = useState<string | null>(null);
    const [isResetOpen, setIsResetOpen] = useState(false);

    const activeCategory = CATEGORIES.find((c) => c.key === activeKey)!;
    const items = lovs[activeKey] || [];
    const filteredItems = useMemo(() => {
        const q = search.toLowerCase();
        return items.filter((it) => it.toLowerCase().includes(q));
    }, [items, search]);

    const saveList = (nextItems: string[], onSuccess?: () => void) => {
        router.put(
            '/master-data',
            { category: activeCategory.dbCategory, items: nextItems },
            {
                preserveScroll: true,
                onSuccess,
                onError: () => toast('Failed to update master data list', 'error'),
            },
        );
    };

    const handleAdd = (e: React.FormEvent) => {
        e.preventDefault();
        const val = newItem.trim();
        if (!val) return;
        if (items.some((x) => x.toLowerCase() === val.toLowerCase())) {
            toast('Item already exists in this list', 'warning');
            return;
        }
        saveList([val, ...items], () => setNewItem(''));
    };

    const confirmDelete = () => {
        if (!itemToDelete) return;
        saveList(
            items.filter((x) => x !== itemToDelete),
            () => setItemToDelete(null),
        );
    };

    const confirmResetDefaults = () => {
        router.post(
            '/master-data/restore',
            {},
            {
                preserveScroll: true,
                onSuccess: () => setIsResetOpen(false),
            },
        );
    };

    return (
        <TraceLayout>
            <div className="space-y-5">
                <PageHeader
                    breadcrumb="Master Data (LoVs)"
                    title="Master Data & Lists of Values"
                    countLabel={`${items.length} Entries`}
                    subtitle={
                        <>
                            <Database className="h-3 w-3 text-blue-600" />
                            <span>Manage Station IDs, Credit Customers, and Dropdown LoVs persisted in MySQL</span>
                        </>
                    }
                    actions={
                        <Button variant="outline" size="md" onClick={() => setIsResetOpen(true)}>
                            <RotateCcw className="h-4 w-4 text-slate-600" />
                            <span>Restore Default LoVs</span>
                        </Button>
                    }
                />

                <div className="grid grid-cols-1 lg:grid-cols-4 gap-5">
                    <div className="bg-white rounded-xl border border-slate-200 shadow-card p-2 space-y-1 h-fit">
                        {CATEGORIES.map((cat) => (
                            <button
                                type="button"
                                key={cat.key}
                                onClick={() => {
                                    setActiveKey(cat.key);
                                    setSearch('');
                                }}
                                className={`w-full flex items-center justify-between px-3 py-2.5 rounded-lg text-xs font-semibold transition-colors cursor-pointer ${
                                    activeKey === cat.key
                                        ? 'bg-blue-50 text-blue-700'
                                        : 'text-slate-600 hover:bg-slate-50 hover:text-slate-900'
                                }`}
                            >
                                <span>{cat.label}</span>
                                <span
                                    className={`text-[10px] px-2 py-0.5 rounded-full font-bold ${
                                        activeKey === cat.key ? 'bg-blue-600 text-white' : 'bg-slate-100 text-slate-600'
                                    }`}
                                >
                                    {(lovs[cat.key] || []).length}
                                </span>
                            </button>
                        ))}
                    </div>

                    <div className="lg:col-span-3 space-y-4">
                        <form
                            onSubmit={handleAdd}
                            className="p-3 rounded-xl bg-white border border-slate-200 shadow-card flex flex-col sm:flex-row gap-2.5"
                        >
                            <div className="flex-1">
                                <Input
                                    value={newItem}
                                    onChange={(e) => setNewItem(e.target.value)}
                                    placeholder={`Add new ${activeCategory.label}...`}
                                />
                            </div>
                            <Button type="submit" variant="primary" size="md" className="font-bold shrink-0">
                                <Plus className="h-4 w-4" />
                                <span>Add Entry</span>
                            </Button>
                        </form>

                        <div className="bg-white rounded-xl border border-slate-200 shadow-card overflow-hidden">
                            <div className="p-3 border-b border-slate-100">
                                <Input
                                    icon={<Search className="h-4 w-4" />}
                                    value={search}
                                    onChange={(e) => setSearch(e.target.value)}
                                    placeholder="Filter entries..."
                                />
                            </div>

                            <div className="max-h-[520px] overflow-y-auto divide-y divide-slate-100">
                                {filteredItems.length === 0 ? (
                                    <div className="p-8 text-center text-xs text-slate-500">No matching entries.</div>
                                ) : (
                                    filteredItems.map((item) => (
                                        <div
                                            key={item}
                                            className="px-4 py-2.5 flex items-center justify-between hover:bg-slate-50 text-xs"
                                        >
                                            <span className="font-semibold text-slate-800">{item}</span>
                                            <button
                                                type="button"
                                                onClick={() => setItemToDelete(item)}
                                                className="p-1.5 rounded-lg text-slate-400 hover:text-red-600 hover:bg-red-50 cursor-pointer"
                                                title="Remove"
                                            >
                                                <Trash2 className="h-4 w-4" />
                                            </button>
                                        </div>
                                    ))
                                )}
                            </div>
                        </div>
                    </div>
                </div>

                <ConfirmationModal
                    isOpen={Boolean(itemToDelete)}
                    onClose={() => setItemToDelete(null)}
                    onConfirm={confirmDelete}
                    title="Remove Master Data Entry"
                    description={`Remove "${itemToDelete}" from ${activeCategory.label}?`}
                    confirmText="Remove"
                    variant="danger"
                />

                <ConfirmationModal
                    isOpen={isResetOpen}
                    onClose={() => setIsResetOpen(false)}
                    onConfirm={confirmResetDefaults}
                    title="Restore Default LoVs"
                    description="This will restore the active stations (VLX-AG1, VLX-AG2), credit customers, and default LoVs."
                    confirmText="Restore Defaults"
                    variant="warning"
                />
            </div>
        </TraceLayout>
    );
}
