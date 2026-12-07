import type React from 'react';
import { useMemo, useState } from 'react';
import { router, usePage } from '@inertiajs/react';
import { FileSpreadsheet, MapPin, Pencil, PlusCircle, Trash2 } from 'lucide-react';
import { ConfirmationModal } from '@/components/ConfirmationModal';
import { EmptyState, PageHeader, PaginationBar, SortableHead, TableToolbar } from '@/components/PageShell';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useToast } from '@/components/ui/toast';
import { TraceLayout } from '@/layouts/TraceLayout';
import { formatCurrency, getNextIncrementRef, todayIso } from '@/lib/format';
import { ExportService } from '@/services/exportService';
import type { SharedPageProps, ShiftCollectionRecord } from '@/types/trace';

type SortField = 'date' | 'stationId' | 'customer' | 'purpose' | 'paymentType' | 'amount';

interface ShiftCollectionsProps {
    collections: ShiftCollectionRecord[];
    selectedStation: string;
}

export default function ShiftCollectionsIndex({ collections, selectedStation }: ShiftCollectionsProps) {
    const { props } = usePage<SharedPageProps>();
    const lovs = props.lovs!;
    const { toast } = useToast();

    const [searchTerm, setSearchTerm] = useState('');
    const [purposeFilter, setPurposeFilter] = useState('all');
    const [paymentFilter, setPaymentFilter] = useState('all');
    const [sortField, setSortField] = useState<SortField>('date');
    const [sortOrder, setSortOrder] = useState<'asc' | 'desc'>('desc');
    const [currentPage, setCurrentPage] = useState(1);
    const [pageSize, setPageSize] = useState(10);

    const [isModalOpen, setIsModalOpen] = useState(false);
    const [editing, setEditing] = useState<ShiftCollectionRecord | null>(null);
    const [toDelete, setToDelete] = useState<ShiftCollectionRecord | null>(null);
    const [isDeleting, setIsDeleting] = useState(false);
    const [isSaving, setIsSaving] = useState(false);

    // Core details
    const [date, setDate] = useState(todayIso());
    const [stationId, setStationId] = useState('');
    const [shift, setShift] = useState('1ST SHIFT');
    const [customer, setCustomer] = useState('');
    const [purpose, setPurpose] = useState('Credit Payment');
    const [amount, setAmount] = useState<number>(0);

    // Payment & reference details
    const [paymentType, setPaymentType] = useState('Cash');
    const [depositSlipRef, setDepositSlipRef] = useState('');
    const [soaRef, setSoaRef] = useState('');
    const [crArNo, setCrArNo] = useState('');
    const [mayaPaymentRef, setMayaPaymentRef] = useState('');
    const [checkNo, setCheckNo] = useState('');
    const [checkDate, setCheckDate] = useState('');
    const [issuingBank, setIssuingBank] = useState('');
    const [remarks, setRemarks] = useState('');

    const openModal = (rec?: ShiftCollectionRecord) => {
        if (rec) {
            setEditing(rec);
            setDate(rec.date);
            setStationId(rec.stationId);
            setShift(rec.shift);
            setCustomer(rec.customer);
            setPurpose(rec.purpose);
            setAmount(Number(rec.amount) || 0);
            setPaymentType(rec.paymentType);
            setDepositSlipRef(rec.depositSlipRef);
            setSoaRef(rec.soaRef);
            setCrArNo(rec.crArNo);
            setMayaPaymentRef(rec.mayaPaymentRef);
            setCheckNo(rec.checkNo);
            setCheckDate(rec.checkDate);
            setIssuingBank(rec.issuingBank);
            setRemarks(rec.remarks || '');
        } else {
            setEditing(null);
            setDate(todayIso());
            setStationId(selectedStation !== 'All Stations' ? selectedStation : lovs.stations[0] || 'VLX-AG1');
            setShift(lovs.shifts[0] || '1ST SHIFT');
            setCustomer('');
            setPurpose(lovs.purposes[1] || lovs.purposes[0] || 'Credit Payment');
            setAmount(0);
            setPaymentType(lovs.paymentTypes[0] || 'Cash');
            setDepositSlipRef(
                getNextIncrementRef(
                    'COL-SLIP',
                    collections.map((r) => r.depositSlipRef),
                ),
            );
            setSoaRef('');
            setCrArNo('');
            setMayaPaymentRef('');
            setCheckNo('');
            setCheckDate('');
            setIssuingBank('');
            setRemarks('');
        }
        setIsModalOpen(true);
    };

    const handleSave = (e: React.FormEvent) => {
        e.preventDefault();
        if (!date || !stationId || !shift) {
            toast('Please fill in Date, Station ID, and Shift.', 'warning');
            return;
        }
        if (!customer.trim()) {
            toast('Please select or enter a Credit Customer.', 'warning');
            return;
        }
        if (!amount || Number(amount) <= 0) {
            toast('Please enter a valid collection Amount greater than 0.', 'warning');
            return;
        }
        setIsSaving(true);
        const payload = {
            date,
            stationId,
            shift,
            customer: customer.trim(),
            purpose,
            depositSlipRef: depositSlipRef.trim(),
            soaRef: soaRef.trim(),
            paymentType,
            crArNo: crArNo.trim(),
            amount: String(Number(amount) || 0),
            mayaPaymentRef: mayaPaymentRef.trim(),
            checkNo: checkNo.trim(),
            checkDate,
            issuingBank: issuingBank.trim(),
            remarks: remarks.trim(),
        };

        const options = {
            preserveScroll: true,
            onSuccess: () => setIsModalOpen(false),
            onError: (errors: Record<string, string>) => {
                const msg = Object.values(errors)[0] || 'Failed to save shift collection';
                toast(msg, 'error');
            },
            onFinish: () => setIsSaving(false),
        };

        if (editing) {
            router.put(`/shift-collections/${editing.id}`, payload, options);
        } else {
            router.post('/shift-collections', payload, options);
        }
    };

    const confirmDelete = () => {
        if (!toDelete) return;
        setIsDeleting(true);
        router.delete(`/shift-collections/${toDelete.id}`, {
            preserveScroll: true,
            onSuccess: () => setToDelete(null),
            onError: () => toast('Failed to delete collection', 'error'),
            onFinish: () => setIsDeleting(false),
        });
    };

    const handleSort = (field: SortField) => {
        if (sortField === field) setSortOrder((o) => (o === 'asc' ? 'desc' : 'asc'));
        else {
            setSortField(field);
            setSortOrder('asc');
        }
    };

    const filtered = useMemo(() => {
        const q = searchTerm.toLowerCase();
        const list = collections.filter((r) => {
            const matchPurpose = purposeFilter === 'all' || r.purpose === purposeFilter;
            const matchPayment = paymentFilter === 'all' || r.paymentType === paymentFilter;
            const matchSearch =
                !q ||
                r.customer.toLowerCase().includes(q) ||
                r.crArNo.toLowerCase().includes(q) ||
                r.soaRef.toLowerCase().includes(q) ||
                r.depositSlipRef.toLowerCase().includes(q) ||
                r.stationId.toLowerCase().includes(q);
            return matchPurpose && matchPayment && matchSearch;
        });

        list.sort((a, b) => {
            let cmp = 0;
            switch (sortField) {
                case 'stationId':
                    cmp = a.stationId.localeCompare(b.stationId);
                    break;
                case 'customer':
                    cmp = a.customer.localeCompare(b.customer);
                    break;
                case 'purpose':
                    cmp = a.purpose.localeCompare(b.purpose);
                    break;
                case 'paymentType':
                    cmp = a.paymentType.localeCompare(b.paymentType);
                    break;
                case 'amount':
                    cmp = (Number(a.amount) || 0) - (Number(b.amount) || 0);
                    break;
                case 'date':
                default:
                    cmp = (a.date || '').localeCompare(b.date || '');
                    break;
            }
            return sortOrder === 'asc' ? cmp : -cmp;
        });
        return list;
    }, [collections, purposeFilter, paymentFilter, searchTerm, sortField, sortOrder]);

    const totalEntries = filtered.length;
    const totalPages = Math.max(1, Math.ceil(totalEntries / pageSize));
    const validPage = Math.min(currentPage, totalPages);
    const paginated = useMemo(
        () => filtered.slice((validPage - 1) * pageSize, validPage * pageSize),
        [filtered, validPage, pageSize],
    );

    const totalCollection = useMemo(() => filtered.reduce((s, r) => s + (Number(r.amount) || 0), 0), [filtered]);

    return (
        <TraceLayout selectedStation={selectedStation}>
            <div className="space-y-5">
                <PageHeader
                    breadcrumb="Shift Collections"
                    title="Shift Collection Registry"
                    countLabel={`${totalEntries} ${totalEntries === 1 ? 'Collection' : 'Collections'}`}
                    subtitle={
                        <>
                            <MapPin className="h-3 w-3 text-blue-600" />
                            <span>Shift Collection Registry — Customer AR, SOA &amp; Payment Tracking</span>
                        </>
                    }
                    actions={
                        <>
                            <Button
                                variant="outline"
                                size="md"
                                onClick={() => {
                                    void ExportService.exportShiftCollections(filtered);
                                    toast('Exported Shift Collection Registry to Excel', 'success');
                                }}
                                className="font-semibold"
                            >
                                <FileSpreadsheet className="h-4 w-4 text-emerald-600" />
                                <span>Export Excel</span>
                            </Button>
                            <Button variant="primary" size="md" onClick={() => openModal()} className="font-bold">
                                <PlusCircle className="h-4 w-4" />
                                <span>Add Collection</span>
                            </Button>
                        </>
                    }
                />

                <div className="p-4 rounded-xl bg-white border border-slate-200 shadow-card flex items-center justify-between">
                    <div>
                        <div className="text-[11px] font-bold uppercase tracking-wider text-slate-400">
                            Total Collection (Filtered)
                        </div>
                        <div className="text-2xl font-extrabold text-blue-700 mt-0.5 font-mono">
                            ₱{formatCurrency(totalCollection)}
                        </div>
                    </div>
                    <div className="text-xs text-slate-500 font-medium">
                        {lovs.creditCustomers.length} Credit Customers loaded
                    </div>
                </div>

                <TableToolbar
                    searchTerm={searchTerm}
                    onSearchChange={(v) => {
                        setSearchTerm(v);
                        setCurrentPage(1);
                    }}
                    searchPlaceholder="Search by Customer, CR/AR #, SOA Ref, Deposit Slip..."
                    pageSize={pageSize}
                    onPageSizeChange={(n) => {
                        setPageSize(n);
                        setCurrentPage(1);
                    }}
                    filters={
                        <>
                            <select
                                value={purposeFilter}
                                onChange={(e) => {
                                    setPurposeFilter(e.target.value);
                                    setCurrentPage(1);
                                }}
                                className="h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold text-slate-700 cursor-pointer"
                            >
                                <option value="all">All Purposes</option>
                                {lovs.purposes.map((p) => (
                                    <option key={p} value={p}>
                                        {p}
                                    </option>
                                ))}
                            </select>
                            <select
                                value={paymentFilter}
                                onChange={(e) => {
                                    setPaymentFilter(e.target.value);
                                    setCurrentPage(1);
                                }}
                                className="h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold text-slate-700 cursor-pointer"
                            >
                                <option value="all">All Payment Types</option>
                                {lovs.paymentTypes.map((p) => (
                                    <option key={p} value={p}>
                                        {p}
                                    </option>
                                ))}
                            </select>
                        </>
                    }
                />

                {paginated.length === 0 ? (
                    <EmptyState
                        title="No Shift Collections Found"
                        description="Record a customer payment or prepayment collection for this shift."
                        actionLabel="Add Collection"
                        onAction={() => openModal()}
                    />
                ) : (
                    <div className="space-y-3">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <SortableHead field="date" activeField={sortField} onSort={handleSort}>
                                        Date &amp; Station
                                    </SortableHead>
                                    <SortableHead field="customer" activeField={sortField} onSort={handleSort}>
                                        Customer
                                    </SortableHead>
                                    <SortableHead field="purpose" activeField={sortField} onSort={handleSort}>
                                        Purpose &amp; Refs
                                    </SortableHead>
                                    <SortableHead field="paymentType" activeField={sortField} onSort={handleSort}>
                                        Payment Type
                                    </SortableHead>
                                    <SortableHead
                                        field="amount"
                                        activeField={sortField}
                                        onSort={handleSort}
                                        className="text-right"
                                    >
                                        Amount
                                    </SortableHead>
                                    <TableHead className="text-right">Actions</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {paginated.map((r) => (
                                    <TableRow
                                        key={r.id}
                                        onClick={() => openModal(r)}
                                        className="cursor-pointer hover:bg-blue-50/40"
                                    >
                                        <TableCell>
                                            <div className="font-bold text-slate-900">{r.stationId}</div>
                                            <div className="text-[11px] text-slate-500">
                                                {r.date} • {r.shift}
                                            </div>
                                        </TableCell>
                                        <TableCell className="max-w-xs">
                                            <div className="font-semibold text-slate-900 truncate" title={r.customer}>
                                                {r.customer}
                                            </div>
                                            {r.remarks && (
                                                <div className="text-[11px] text-slate-400 truncate">{r.remarks}</div>
                                            )}
                                        </TableCell>
                                        <TableCell>
                                            <div className="font-semibold text-slate-800">{r.purpose}</div>
                                            <div className="text-[11px] font-mono text-slate-500">
                                                {r.crArNo ? `CR/AR: ${r.crArNo}` : ''}{' '}
                                                {r.soaRef ? `• SOA: ${r.soaRef}` : ''}
                                            </div>
                                        </TableCell>
                                        <TableCell>
                                            <Badge variant="default">{r.paymentType}</Badge>
                                            {r.checkNo && (
                                                <div className="text-[10px] text-slate-500 mt-0.5">
                                                    Chk #{r.checkNo}
                                                </div>
                                            )}
                                            {r.mayaPaymentRef && (
                                                <div className="text-[10px] text-slate-500 mt-0.5">
                                                    Maya: {r.mayaPaymentRef}
                                                </div>
                                            )}
                                        </TableCell>
                                        <TableCell className="text-right font-mono font-bold text-slate-900">
                                            ₱{formatCurrency(r.amount)}
                                        </TableCell>
                                        <TableCell className="text-right" onClick={(e) => e.stopPropagation()}>
                                            <div className="flex items-center justify-end gap-1">
                                                <button
                                                    type="button"
                                                    onClick={() => openModal(r)}
                                                    className="p-2 rounded-lg text-slate-500 hover:text-blue-700 hover:bg-blue-50 cursor-pointer"
                                                    title="Edit"
                                                >
                                                    <Pencil className="h-4 w-4" />
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => setToDelete(r)}
                                                    className="p-2 rounded-lg text-slate-500 hover:text-red-600 hover:bg-red-50 cursor-pointer"
                                                    title="Delete"
                                                >
                                                    <Trash2 className="h-4 w-4" />
                                                </button>
                                            </div>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>

                        <PaginationBar
                            currentPage={validPage}
                            totalPages={totalPages}
                            totalEntries={totalEntries}
                            pageSize={pageSize}
                            onPageChange={setCurrentPage}
                        />
                    </div>
                )}

                {/* Single-Page CRUD Modal */}
                <Modal
                    isOpen={isModalOpen}
                    onClose={() => setIsModalOpen(false)}
                    title={editing ? 'Edit Shift Collection' : 'New Shift Collection'}
                    description="Complete all collection details in one organized form."
                    maxWidth="4xl"
                >
                    <form onSubmit={handleSave} className="space-y-4">
                        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
                            <div className="space-y-4">
                                <div className="p-4 rounded-xl border border-slate-200 bg-slate-50/60 space-y-3">
                                    <h4 className="text-xs font-bold uppercase tracking-wider text-slate-600">
                                        Station &amp; Shift
                                    </h4>
                                    <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Date <span className="text-red-500">*</span>
                                            </label>
                                            <Input
                                                type="date"
                                                value={date}
                                                onChange={(e) => setDate(e.target.value)}
                                                required
                                            />
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Station ID <span className="text-red-500">*</span>
                                            </label>
                                            <select
                                                value={stationId}
                                                onChange={(e) => setStationId(e.target.value)}
                                                className="w-full h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold"
                                                required
                                            >
                                                {lovs.stations.map((st) => (
                                                    <option key={st} value={st}>
                                                        {st}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Shift <span className="text-red-500">*</span>
                                            </label>
                                            <select
                                                value={shift}
                                                onChange={(e) => setShift(e.target.value)}
                                                className="w-full h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold"
                                            >
                                                {lovs.shifts.map((s) => (
                                                    <option key={s} value={s}>
                                                        {s}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                    </div>
                                </div>

                                <div className="p-4 rounded-xl border border-slate-200 bg-white space-y-3">
                                    <h4 className="text-xs font-bold uppercase tracking-wider text-slate-600">
                                        Customer &amp; Collection Amount
                                    </h4>
                                    <div className="space-y-3">
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Credit Customer <span className="text-red-500">*</span>
                                            </label>
                                            <Input
                                                list="trace-credit-customers"
                                                value={customer}
                                                onChange={(e) => setCustomer(e.target.value)}
                                                placeholder="Start typing customer name (436+ customers)..."
                                                required
                                            />
                                            <datalist id="trace-credit-customers">
                                                {lovs.creditCustomers.map((c) => (
                                                    <option key={c} value={c} />
                                                ))}
                                            </datalist>
                                        </div>

                                        <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                            <div>
                                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                    Purpose <span className="text-red-500">*</span>
                                                </label>
                                                <select
                                                    value={purpose}
                                                    onChange={(e) => setPurpose(e.target.value)}
                                                    className="w-full h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold"
                                                >
                                                    {lovs.purposes.map((p) => (
                                                        <option key={p} value={p}>
                                                            {p}
                                                        </option>
                                                    ))}
                                                </select>
                                            </div>
                                            <div>
                                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                    Amount (₱) <span className="text-red-500">*</span>
                                                </label>
                                                <Input
                                                    type="number"
                                                    step="0.01"
                                                    value={amount}
                                                    onChange={(e) => setAmount(Number(e.target.value) || 0)}
                                                    required
                                                />
                                            </div>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div className="space-y-4">
                                <div className="p-4 rounded-xl border border-slate-200 bg-slate-50/60 space-y-3">
                                    <h4 className="text-xs font-bold uppercase tracking-wider text-slate-600">
                                        Payment &amp; Slip References
                                    </h4>
                                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Payment Type <span className="text-red-500">*</span>
                                            </label>
                                            <select
                                                value={paymentType}
                                                onChange={(e) => setPaymentType(e.target.value)}
                                                className="w-full h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold"
                                            >
                                                {lovs.paymentTypes.map((p) => (
                                                    <option key={p} value={p}>
                                                        {p}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Deposit Slip Ref.
                                            </label>
                                            <Input
                                                value={depositSlipRef}
                                                onChange={(e) => setDepositSlipRef(e.target.value)}
                                                placeholder="Auto-generated or enter slip #"
                                            />
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                CR/AR #
                                            </label>
                                            <Input value={crArNo} onChange={(e) => setCrArNo(e.target.value)} />
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                SOA Ref
                                            </label>
                                            <Input value={soaRef} onChange={(e) => setSoaRef(e.target.value)} />
                                        </div>
                                    </div>
                                </div>

                                <div className="p-4 rounded-xl border border-slate-200 bg-white space-y-3">
                                    <h4 className="text-xs font-bold uppercase tracking-wider text-slate-600">
                                        Digital / Check &amp; Remarks (Optional)
                                    </h4>
                                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Maya Payment Ref
                                            </label>
                                            <Input
                                                value={mayaPaymentRef}
                                                onChange={(e) => setMayaPaymentRef(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Check #
                                            </label>
                                            <Input value={checkNo} onChange={(e) => setCheckNo(e.target.value)} />
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Check Date
                                            </label>
                                            <Input
                                                type="date"
                                                value={checkDate}
                                                onChange={(e) => setCheckDate(e.target.value)}
                                            />
                                        </div>
                                        <div>
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Issuing Bank
                                            </label>
                                            <Input
                                                value={issuingBank}
                                                onChange={(e) => setIssuingBank(e.target.value)}
                                            />
                                        </div>
                                        <div className="sm:col-span-2">
                                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                                Remarks
                                            </label>
                                            <Input value={remarks} onChange={(e) => setRemarks(e.target.value)} />
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <div className="flex items-center justify-end gap-2 pt-3 border-t border-slate-200">
                            <Button type="button" variant="outline" onClick={() => setIsModalOpen(false)}>
                                Cancel
                            </Button>
                            <Button type="submit" variant="primary" isLoading={isSaving} className="font-bold">
                                {editing ? 'Update Collection' : 'Save Collection'}
                            </Button>
                        </div>
                    </form>
                </Modal>

                <ConfirmationModal
                    isOpen={Boolean(toDelete)}
                    onClose={() => setToDelete(null)}
                    onConfirm={confirmDelete}
                    title="Delete Shift Collection"
                    description={`Delete collection for "${toDelete?.customer}" (₱${formatCurrency(toDelete?.amount)})?`}
                    confirmText="Delete"
                    variant="danger"
                    isLoading={isDeleting}
                />
            </div>
        </TraceLayout>
    );
}
