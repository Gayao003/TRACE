export type UserRole = 'admin' | 'supervisor' | 'station_clerk';

export interface TraceUser {
    id: number;
    name: string;
    username: string | null;
    email: string;
    role: UserRole;
    assignedStations: string[] | null;
    isActive: boolean;
    createdAt: string;
    updatedAt: string;
}

export type DecimalValue = number | string;

export interface ShiftDepositRecord {
    id: number;
    userId: number | null;
    stationId: string;
    date: string;
    shift: string;
    depositSlipRef: string;
    source: string;
    amount: DecimalValue;
    depositType: string;
    bankName: string;
    bankAccountNo: string;
    createdBy: string;
    createdAt: string;
    updatedAt: string;
}

export interface ShiftCollectionRecord {
    id: number;
    userId: number | null;
    date: string;
    stationId: string;
    shift: string;
    customer: string;
    purpose: string;
    depositSlipRef: string;
    soaRef: string;
    paymentType: string;
    crArNo: string;
    amount: DecimalValue;
    mayaPaymentRef: string;
    checkNo: string;
    checkDate: string;
    issuingBank: string;
    remarks: string | null;
    createdBy: string;
    createdAt: string;
    updatedAt: string;
}

export type BankPickupStatus = 'In-transit' | 'Deposited';

export interface BankPickupRecord {
    id: number;
    userId: number | null;
    stationId: string;
    pickUpDate: string;
    pickUpTime: string;
    bankRepresentative: string;
    depositSlipRef: string;
    depositType: string;
    slipAmount: DecimalValue;
    countedAmount: DecimalValue;
    status: BankPickupStatus;
    createdBy: string;
    createdAt: string;
    updatedAt: string;
}

export interface VdsEntryRecord {
    id: number;
    userId: number | null;
    stationId: string;
    date: string;
    depositSlipRef: string;
    vdsRefNo: string;
    depositDate: string;
    depositTime: string;
    depositType: string;
    amount: DecimalValue;
    createdBy: string;
    createdAt: string;
    updatedAt: string;
}

export interface DsrReconcilingItem {
    item: string;
    amount: DecimalValue;
}

export interface DsrReportRecord {
    id: number;
    userId: number | null;
    stationId: string;
    station: string;
    date: string;
    shift: string;
    cashToBeAccounted: DecimalValue;
    cashOnHand: DecimalValue;
    variance: DecimalValue;
    dateDeposited: string;
    cashDeposited: DecimalValue;
    debit: DecimalValue;
    credit: DecimalValue;
    gcash: DecimalValue;
    paymaya: DecimalValue;
    reconcilingItems: DsrReconcilingItem[];
    createdBy: string;
    createdAt: string;
    updatedAt: string;
}

export interface MasterLovConfig {
    stations: string[];
    shifts: string[];
    sources: string[];
    depositTypes: string[];
    purposes: string[];
    paymentTypes: string[];
    products: string[];
    readingTypes: string[];
    creditCustomers: string[];
}

export interface SharedPageProps {
    appName: string;
    status: string | null;
    auth: {
        user: TraceUser | null;
        canManageAdmin: boolean;
    };
    lovs?: MasterLovConfig;
    [key: string]: unknown;
}
