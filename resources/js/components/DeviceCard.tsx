import { Badge, Card, Text } from '@fluxui-dev/react';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { BatteryStatus, WifiStatus } from '@/components/DeviceSignal';
import { deviceName, timeAgo, type Device } from '@/types/device';

export default function DeviceCard({ device }: { device: Device }) {
    const details: [string, ReactNode][] = [
        ['Device ID', device.friendly_id],
        ['MAC address', device.mac_address],
        ['Battery', <BatteryStatus volts={device.last_battery_voltage} />],
        ['WiFi signal', <WifiStatus rssi={device.last_rssi_level} />],
        ['Firmware', device.last_firmware_version ?? '—'],
        ['Last seen', timeAgo(device.last_refreshed_at)],
    ];

    return (
        <Card>
            <Card.Header>
                <Card.Heading>
                    <Link href={`/devices/${device.id}`} className="hover:underline">
                        {deviceName(device)}
                    </Link>
                </Card.Heading>
                <Card.Actions>
                    <Badge size="sm">{device.model.toUpperCase()}</Badge>
                </Card.Actions>
            </Card.Header>
            <Card.Body>
                <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                    {details.map(([label, value]) => (
                        <div key={label} className="contents">
                            <dt>
                                <Text size="sm" variant="subtle">
                                    {label}
                                </Text>
                            </dt>
                            <dd>
                                <Text size="sm" className="font-mono">
                                    {value}
                                </Text>
                            </dd>
                        </div>
                    ))}
                </dl>
            </Card.Body>
        </Card>
    );
}
