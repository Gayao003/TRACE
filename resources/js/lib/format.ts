import type { DecimalValue } from '@/types/trace';

export const STATION_LOCATIONS: Record<string, string> = {
    'VLX-AG1': 'Velox Agusan 1 • CDO, MisOr',
    'VLX-AG2': 'Velox Agusan 2 • CDO, MisOr',
};

export const STATION_DSR_NAMES: Record<string, string> = {
    'VLX-AG1': 'Mindanao : Region X : MisOr : CDO : Agusan 1',
    'VLX-AG2': 'Mindanao : Region X : MisOr : CDO : Agusan 2',
};

export function formatStationOption(stationId: string): string {
    if (!stationId || stationId === 'All Stations') return 'All Stations';
    const loc = STATION_LOCATIONS[stationId];
    return loc ? `${stationId} — ${loc}` : stationId;
}

export const formatCurrency = (val: DecimalValue | undefined | null): string => {
    const n = Number(val) || 0;
    return n.toLocaleString('en-PH', {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
    });
};

export const todayIso = (): string => new Date().toISOString().slice(0, 10);

export const nowTimeHHMM = (): string => {
    const d = new Date();
    return `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
};

export const getNextIncrementRef = (prefix: string, existingRefs: (string | undefined)[]): string => {
    const regex = new RegExp(`^${prefix}-(\\d+)$`, 'i');
    let maxNum = 0;
    for (const ref of existingRefs) {
        if (!ref) continue;
        const match = ref.trim().match(regex);
        if (match) {
            const n = parseInt(match[1], 10);
            if (!Number.isNaN(n) && n > maxNum) maxNum = n;
        }
    }
    const next = String(maxNum + 1).padStart(4, '0');
    return `${prefix}-${next}`;
};
