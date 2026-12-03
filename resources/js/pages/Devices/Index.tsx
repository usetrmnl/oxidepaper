import { Badge, Button, Card, Heading, Modal, Text } from '@fluxui-dev/react';
import { PlusIcon } from '@heroicons/react/24/outline';
import { TrmnlIcon } from '@/components/TrmnlIcon';
import { usePoll } from '@inertiajs/react';
import type { ReactNode } from 'react';
import AddDeviceModal from '@/components/AddDeviceModal';
import DeviceCard from '@/components/DeviceCard';
import AppLayout from '@/layouts/AppLayout';
import type { Device } from '@/types/device';

interface Props {
    devices: Device[];
    pending_devices: Device[];
    server_url: string;
    app_url: string;
    app_url_is_local: boolean;
}

export default function Devices({ devices, pending_devices, server_url, app_url, app_url_is_local }: Props) {
    usePoll(3000, { only: ['pending_devices', 'devices'] });

    return (
        <div className="space-y-6">
            <div className="flex items-center gap-3">
                <Heading size="xl" level={1}>
                    Devices
                </Heading>
                <div className="flex-1" />
                <div className="relative">
                    <Modal.Trigger name="add-device">
                        <Button variant="primary" icon={PlusIcon}>
                            Add device
                        </Button>
                    </Modal.Trigger>
                    {pending_devices.length > 0 && (
                        <Badge
                            variant="solid"
                            color="yellow"
                            className="pointer-events-none absolute -top-2.5 -right-2.5"
                            aria-label={`${pending_devices.length} waiting for approval`}
                        >
                            {pending_devices.length}
                        </Badge>
                    )}
                </div>
            </div>

            {devices.length === 0 ? (
                <Card className="flex flex-col items-center gap-3 py-12 text-center">
                    <TrmnlIcon className="size-10 text-zinc-400" />
                    <Heading>No devices yet</Heading>
                    <Text variant="subtle">Connect a TRMNL to this server and approve it to see it here.</Text>
                    <Modal.Trigger name="add-device">
                        <Button icon={PlusIcon}>Add device</Button>
                    </Modal.Trigger>
                </Card>
            ) : (
                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                    {devices.map((device) => (
                        <DeviceCard key={device.id} device={device} />
                    ))}
                </div>
            )}

            <AddDeviceModal
                pendingDevices={pending_devices}
                serverUrl={server_url}
                appUrl={app_url}
                appUrlIsLocal={app_url_is_local}
            />
        </div>
    );
}

Devices.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
