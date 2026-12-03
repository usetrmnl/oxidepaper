export interface Device {
    id: number;
    name: string | null;
    mac_address: string;
    friendly_id: string;
    model: string;
    palette: string | null;
    width: number | null;
    height: number | null;
    default_refresh_interval: number;
    special_function: SpecialFunction;
    maximum_compatibility: boolean;
    temperature_profile: TemperatureProfile;
    playlist_index: number;
    screen_started_at: string | null;
    timezone: string;
    current_screen_image: string | null;
    last_battery_voltage: number | null;
    last_rssi_level: number | null;
    last_firmware_version: string | null;
    last_refreshed_at: string | null;
    approved_at: string | null;
    created_at: string;
}

export type SpecialFunction = 'none' | 'sleep' | 'add_wifi';

export type TemperatureProfile = 'default' | 'a' | 'b';

export interface ModelOption {
    name: string;
    label: string;
    kind: string;
    width: number;
    height: number;
    palette_ids: string[];
    default_palette_id: string | null;
}

export interface PaletteOption {
    id: string;
    name: string;
    /** Whether the palette has colors beyond grays. */
    color: boolean;
}

export interface DeviceLog {
    id: number;
    device_timestamp: string;
    log_entry: string;
    created_at: string;
}

export function deviceName(device: Device): string {
    return device.name ?? device.friendly_id;
}

const relativeTime = new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' });

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['day', 86_400],
    ['hour', 3_600],
    ['minute', 60],
    ['second', 1],
];

export function timeAgo(timestamp: string | null): string {
    if (!timestamp) {
        return 'Never';
    }

    const seconds = (new Date(timestamp).getTime() - Date.now()) / 1000;
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];

    return relativeTime.format(Math.round(seconds / size), unit);
}

/** Linear from 3.0 V (empty) to 4.2 V (full), matching `trmnl::battery_percentage`. */
export function batteryPercent(volts: number): number {
    return Math.floor(Math.min(Math.max((volts - 3.0) / 1.2, 0), 1) * 100);
}

/** Signal quality as TRMNL reports `wifi_strength`: -100 dBm is 0%, -50 dBm and above is 100%. */
export function wifiPercent(rssi: number): number {
    return Math.min(Math.max(2 * (rssi + 100), 0), 100);
}

/** Signal bars from 0 (none) to 3 (strong). */
export function wifiStrength(rssi: number): 0 | 1 | 2 | 3 {
    if (rssi >= 0) {
        return 0;
    }
    if (rssi <= -80) {
        return 1;
    }
    if (rssi <= -60) {
        return 2;
    }

    return 3;
}
