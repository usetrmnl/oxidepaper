import { Heading, Navbar, Text } from '@fluxui-dev/react';
import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { deviceName, type Device } from '@/types/device';

interface Props {
    device: Device;
    children: ReactNode;
}

export default function DeviceLayout({ device, children }: Props) {
    const base = `/devices/${device.id}`;
    const path = usePage().url.split(/[?#]/)[0].replace(/\/$/, '');

    return (
        <div className="space-y-8">
            <div className="space-y-4">
                <div className="flex items-start gap-3">
                    <div className="min-w-0">
                        <Heading size="xl" level={1} className="text-4xl font-bold tracking-tight">
                            {deviceName(device)}
                        </Heading>
                        <Text variant="subtle" className="font-mono">
                            {device.friendly_id} · {device.model.toUpperCase()}
                        </Text>
                    </div>
                </div>

                <Navbar aria-label="Device" className="border-b border-zinc-200 dark:border-zinc-700">
                    <Navbar.Item href={base} current={path === base}>
                        Screens
                    </Navbar.Item>
                    <Navbar.Item href={`${base}/settings`}>Settings</Navbar.Item>
                    <Navbar.Item href={`${base}/logs`}>Logs</Navbar.Item>
                </Navbar>
            </div>

            {children}
        </div>
    );
}
