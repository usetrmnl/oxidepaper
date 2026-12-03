import { Tooltip } from '@fluxui-dev/react';
import {
    BatteryFull,
    BatteryLow,
    BatteryMedium,
    Wifi,
    WifiHigh,
    WifiLow,
    WifiZero,
    type LucideIcon,
} from 'lucide-react';
import { batteryPercent, wifiPercent, wifiStrength } from '@/types/device';

const wifiIcons: LucideIcon[] = [WifiZero, WifiLow, WifiHigh, Wifi];

export function BatteryStatus({ volts }: { volts: number | null }) {
    if (volts == null) {
        return '—';
    }

    const percent = batteryPercent(volts);
    const Icon = percent > 60 ? BatteryFull : percent < 20 ? BatteryLow : BatteryMedium;

    return <StatusIcon icon={Icon} label={`Battery ${volts.toFixed(2)} V (${percent}%)`} />;
}

export function WifiStatus({ rssi }: { rssi: number | null }) {
    if (rssi == null) {
        return '—';
    }

    return <StatusIcon icon={wifiIcons[wifiStrength(rssi)]} label={`WiFi ${rssi} dBm (${wifiPercent(rssi)}%)`} />;
}

function StatusIcon({ icon: Icon, label }: { icon: LucideIcon; label: string }) {
    return (
        <Tooltip content={label} position="bottom">
            <span tabIndex={0} aria-label={label} className="inline-flex align-middle">
                <Icon className="size-5" aria-hidden />
            </span>
        </Tooltip>
    );
}
