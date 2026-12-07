import type React from 'react';
import { useMemo, useState } from 'react';
import { router, usePage } from '@inertiajs/react';
import { Pencil, PlusCircle, ShieldCheck, Trash2, Users } from 'lucide-react';
import { ConfirmationModal } from '@/components/ConfirmationModal';
import { EmptyState, PageHeader, PaginationBar, TableToolbar } from '@/components/PageShell';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Modal } from '@/components/ui/modal';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useToast } from '@/components/ui/toast';
import { TraceLayout } from '@/layouts/TraceLayout';
import type { SharedPageProps, TraceUser, UserRole } from '@/types/trace';

interface UsersProps {
    users: TraceUser[];
}

export default function UsersIndex({ users }: UsersProps) {
    const { props } = usePage<SharedPageProps>();
    const lovs = props.lovs!;
    const { toast } = useToast();

    const [searchTerm, setSearchTerm] = useState('');
    const [currentPage, setCurrentPage] = useState(1);
    const [pageSize, setPageSize] = useState(10);

    const [isModalOpen, setIsModalOpen] = useState(false);
    const [editing, setEditing] = useState<TraceUser | null>(null);
    const [toDelete, setToDelete] = useState<TraceUser | null>(null);
    const [isSaving, setIsSaving] = useState(false);
    const [isDeleting, setIsDeleting] = useState(false);

    const [email, setEmail] = useState('');
    const [username, setUsername] = useState('');
    const [name, setName] = useState('');
    const [password, setPassword] = useState('');
    const [role, setRole] = useState<UserRole>('station_clerk');
    const [assignedStation, setAssignedStation] = useState('All Stations');
    const [isActive, setIsActive] = useState(true);

    const openModal = (u?: TraceUser) => {
        if (u) {
            setEditing(u);
            setEmail(u.email);
            setUsername(u.username || '');
            setName(u.name);
            setPassword('');
            setRole(u.role);
            setAssignedStation(u.assignedStations?.[0] || 'All Stations');
            setIsActive(u.isActive !== false);
        } else {
            setEditing(null);
            setEmail('');
            setUsername('');
            setName('');
            setPassword('');
            setRole('station_clerk');
            setAssignedStation('All Stations');
            setIsActive(true);
        }
        setIsModalOpen(true);
    };

    const handleSave = (e: React.FormEvent) => {
        e.preventDefault();
        setIsSaving(true);
        const options = {
            preserveScroll: true,
            onSuccess: () => setIsModalOpen(false),
            onError: (errors: Record<string, string>) => {
                const msg = Object.values(errors)[0] || 'Failed to save user';
                toast(msg, 'error');
            },
            onFinish: () => setIsSaving(false),
        };

        if (editing) {
            router.put(
                `/users/${editing.id}`,
                {
                    name: name.trim(),
                    username: username.trim() || null,
                    role,
                    assignedStations: [assignedStation],
                    isActive,
                },
                options,
            );
        } else {
            router.post(
                '/users',
                {
                    email: email.trim().toLowerCase(),
                    username: username.trim() || null,
                    name: name.trim(),
                    password: password || null,
                    role,
                    assignedStations: [assignedStation],
                    isActive,
                },
                options,
            );
        }
    };

    const confirmDelete = () => {
        if (!toDelete) return;
        setIsDeleting(true);
        router.delete(`/users/${toDelete.id}`, {
            preserveScroll: true,
            onSuccess: () => setToDelete(null),
            onError: () => toast('Unable to remove this user', 'error'),
            onFinish: () => setIsDeleting(false),
        });
    };

    const filtered = useMemo(() => {
        const q = searchTerm.toLowerCase();
        return users.filter(
            (u) =>
                !q ||
                u.email.toLowerCase().includes(q) ||
                (u.username || '').toLowerCase().includes(q) ||
                u.name.toLowerCase().includes(q) ||
                u.role.toLowerCase().includes(q),
        );
    }, [users, searchTerm]);

    const totalEntries = filtered.length;
    const totalPages = Math.max(1, Math.ceil(totalEntries / pageSize));
    const validPage = Math.min(currentPage, totalPages);
    const paginated = useMemo(
        () => filtered.slice((validPage - 1) * pageSize, validPage * pageSize),
        [filtered, validPage, pageSize],
    );

    return (
        <TraceLayout>
            <div className="space-y-5">
                <PageHeader
                    breadcrumb="User Management"
                    title="User Management & RBAC"
                    countLabel={`${totalEntries} ${totalEntries === 1 ? 'User' : 'Users'}`}
                    subtitle={
                        <>
                            <ShieldCheck className="h-3 w-3 text-blue-600" />
                            <span>Manage TRACE Accounts, Roles &amp; Station Assignments in MySQL</span>
                        </>
                    }
                    actions={
                        <Button variant="primary" size="md" onClick={() => openModal()} className="font-bold">
                            <PlusCircle className="h-4 w-4" />
                            <span>Add User</span>
                        </Button>
                    }
                />

                <TableToolbar
                    searchTerm={searchTerm}
                    onSearchChange={(v) => {
                        setSearchTerm(v);
                        setCurrentPage(1);
                    }}
                    searchPlaceholder="Search by Email, Username, Name, Role..."
                    pageSize={pageSize}
                    onPageSizeChange={(n) => {
                        setPageSize(n);
                        setCurrentPage(1);
                    }}
                />

                {paginated.length === 0 ? (
                    <EmptyState
                        title="No Users Found"
                        description="Create TRACE operator accounts with station assignments and roles."
                        actionLabel="Add User"
                        onAction={() => openModal()}
                    />
                ) : (
                    <div className="space-y-3">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>User</TableHead>
                                    <TableHead>Role</TableHead>
                                    <TableHead>Assigned Station</TableHead>
                                    <TableHead>Status</TableHead>
                                    <TableHead className="text-right">Actions</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {paginated.map((u) => (
                                    <TableRow
                                        key={u.id}
                                        onClick={() => openModal(u)}
                                        className="cursor-pointer hover:bg-blue-50/40"
                                    >
                                        <TableCell>
                                            <div className="flex items-center gap-2.5">
                                                <div className="h-8 w-8 rounded-full bg-blue-100 text-blue-700 flex items-center justify-center font-bold text-xs">
                                                    <Users className="h-4 w-4" />
                                                </div>
                                                <div>
                                                    <div className="font-bold text-slate-900">{u.name}</div>
                                                    <div className="text-[11px] text-slate-500">
                                                        {u.email}
                                                        {u.username ? ` • @${u.username}` : ''}
                                                    </div>
                                                </div>
                                            </div>
                                        </TableCell>
                                        <TableCell>
                                            <Badge variant={u.role === 'admin' ? 'default' : 'warning'}>
                                                {u.role.replace('_', ' ').toUpperCase()}
                                            </Badge>
                                        </TableCell>
                                        <TableCell className="font-semibold text-slate-700">
                                            {u.assignedStations?.join(', ') || 'All Stations'}
                                        </TableCell>
                                        <TableCell>
                                            <Badge variant={u.isActive !== false ? 'success' : 'danger'}>
                                                {u.isActive !== false ? 'Active' : 'Inactive'}
                                            </Badge>
                                        </TableCell>
                                        <TableCell className="text-right" onClick={(e) => e.stopPropagation()}>
                                            <div className="flex items-center justify-end gap-1">
                                                <button
                                                    type="button"
                                                    onClick={() => openModal(u)}
                                                    className="p-2 rounded-lg text-slate-500 hover:text-blue-700 hover:bg-blue-50 cursor-pointer"
                                                >
                                                    <Pencil className="h-4 w-4" />
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => setToDelete(u)}
                                                    className="p-2 rounded-lg text-slate-500 hover:text-red-600 hover:bg-red-50 cursor-pointer"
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

                <Modal
                    isOpen={isModalOpen}
                    onClose={() => setIsModalOpen(false)}
                    title={editing ? 'Edit User' : 'Add User'}
                    maxWidth="md"
                >
                    <form onSubmit={handleSave} className="space-y-4">
                        <div>
                            <label className="block text-[11px] font-semibold text-slate-500 mb-1">Email Address</label>
                            <Input
                                type="email"
                                value={email}
                                onChange={(e) => setEmail(e.target.value)}
                                disabled={Boolean(editing)}
                                required
                            />
                        </div>
                        <div className="grid grid-cols-2 gap-3">
                            <div>
                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">Full Name</label>
                                <Input value={name} onChange={(e) => setName(e.target.value)} required />
                            </div>
                            <div>
                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">Username</label>
                                <Input
                                    value={username}
                                    onChange={(e) => setUsername(e.target.value)}
                                    placeholder="e.g. clerk_ag1"
                                />
                            </div>
                        </div>
                        {!editing && (
                            <div>
                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                    Initial Password (default: password)
                                </label>
                                <Input
                                    type="password"
                                    value={password}
                                    onChange={(e) => setPassword(e.target.value)}
                                    placeholder="Leave blank for default"
                                />
                            </div>
                        )}
                        <div className="grid grid-cols-2 gap-3">
                            <div>
                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">Role</label>
                                <select
                                    value={role}
                                    onChange={(e) => setRole(e.target.value as UserRole)}
                                    className="w-full h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold"
                                >
                                    <option value="admin">Admin</option>
                                    <option value="supervisor">Supervisor</option>
                                    <option value="station_clerk">Station Clerk</option>
                                </select>
                            </div>
                            <div>
                                <label className="block text-[11px] font-semibold text-slate-500 mb-1">
                                    Assigned Station
                                </label>
                                <select
                                    value={assignedStation}
                                    onChange={(e) => setAssignedStation(e.target.value)}
                                    className="w-full h-9 px-3 rounded-lg border border-slate-300 bg-white text-xs font-semibold"
                                >
                                    <option value="All Stations">All Stations</option>
                                    {lovs.stations.map((st) => (
                                        <option key={st} value={st}>
                                            {st}
                                        </option>
                                    ))}
                                </select>
                            </div>
                        </div>
                        <label className="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input
                                type="checkbox"
                                checked={isActive}
                                onChange={(e) => setIsActive(e.target.checked)}
                                className="rounded border-slate-300 text-blue-600"
                            />
                            Account Active
                        </label>
                        <div className="flex justify-end gap-2 pt-3 border-t border-slate-200">
                            <Button type="button" variant="outline" onClick={() => setIsModalOpen(false)}>
                                Cancel
                            </Button>
                            <Button type="submit" variant="primary" isLoading={isSaving}>
                                Save User
                            </Button>
                        </div>
                    </form>
                </Modal>

                <ConfirmationModal
                    isOpen={Boolean(toDelete)}
                    onClose={() => setToDelete(null)}
                    onConfirm={confirmDelete}
                    title="Remove User"
                    description={`Remove "${toDelete?.email}" from TRACE Users?`}
                    confirmText="Remove"
                    variant="danger"
                    isLoading={isDeleting}
                />
            </div>
        </TraceLayout>
    );
}
