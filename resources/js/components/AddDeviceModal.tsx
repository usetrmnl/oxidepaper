import { Badge, Button, Callout, Heading, Modal, Text } from '@fluxui-dev/react';
import { InformationCircleIcon } from '@heroicons/react/24/outline';
import { router } from '@inertiajs/react';
import { useEffect } from 'react';
import ServerUrlHint from '@/components/ServerUrlHint';
import { timeAgo, type Device } from '@/types/device';

interface Props {
    pendingDevices: Device[];
    serverUrl: string;
    appUrl: string;
    appUrlIsLocal: boolean;
}

export default function AddDeviceModal({ pendingDevices, serverUrl, appUrl, appUrlIsLocal }: Props) {
    return (
        <Modal name="add-device" className="w-full max-w-lg">
            <AddDeviceContent
                pendingDevices={pendingDevices}
                serverUrl={serverUrl}
                appUrl={appUrl}
                appUrlIsLocal={appUrlIsLocal}
            />
        </Modal>
    );
}

const pairingOptions = { preserveState: true, preserveScroll: true, only: [] as string[] };

/** While open, devices that are already registered may run setup again; the server lets it lapse if the tab dies. */
function usePairingWindow() {
    useEffect(() => {
        const open = () => router.post('/devices/pairing', {}, pairingOptions);
        open();
        const interval = setInterval(open, 60_000);

        return () => {
            clearInterval(interval);
            router.delete('/devices/pairing', pairingOptions);
        };
    }, []);
}

function AddDeviceContent({ pendingDevices, serverUrl, appUrl, appUrlIsLocal }: Props) {
    usePairingWindow();

    return (
        <div className="space-y-6">
            <div>
                <Heading size="lg">Add a device</Heading>
                <Text className="mt-1">Point your TRMNL at this server, then approve it here.</Text>
            </div>

            {appUrlIsLocal && <ServerUrlHint appUrl={appUrl} />}

            <Callout icon={InformationCircleIcon} color="zinc">
                <ol className="list-decimal space-y-1 pl-5 text-sm">
                    <li>Power on the TRMNL and connect to its “TRMNL” WiFi network.</li>
                    <li>
                        In the setup portal, choose a custom server and enter{' '}
                        <code className="font-mono font-medium">{serverUrl}</code>.
                    </li>
                    <li>Join your WiFi. The device registers itself and shows its Device ID.</li>
                    <li>Approve the matching Device ID below.</li>
                </ol>
            </Callout>

            <PendingDevices devices={pendingDevices} />
        </div>
    );
}

function PendingDevices({ devices }: { devices: Device[] }) {
    return (
        <div className="space-y-3">
            <div className="flex items-center gap-2">
                <Heading>Waiting for approval</Heading>
                <div className="flex-1" />
                <LiveIndicator />
            </div>

            {devices.length === 0 ? (
                <Text variant="subtle">
                    No devices are waiting. A device shows up here once it contacts /api/setup. A device that was
                    already added can only set up again while this window is open.
                </Text>
            ) : (
                <ul className="divide-y divide-zinc-200 dark:divide-zinc-700">
                    {devices.map((device) => (
                        <li key={device.id} className="flex items-center gap-3 py-3">
                            <div className="min-w-0 flex-1">
                                <div className="flex items-center gap-2">
                                    <Text variant="strong" className="font-mono">
                                        {device.friendly_id}
                                    </Text>
                                    <Badge size="sm">{device.model.toUpperCase()}</Badge>
                                </div>
                                <Text size="sm" variant="subtle" className="font-mono">
                                    {device.mac_address} · {timeAgo(device.created_at)}
                                </Text>
                            </div>
                            <Button
                                variant="primary"
                                size="sm"
                                href={`/devices/${device.id}/approval`}
                                method="post"
                                preserveState
                                preserveScroll
                            >
                                Approve
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

function LiveIndicator() {
    return (
        <span className="inline-flex items-center gap-1.5 text-xs font-medium text-green-700 dark:text-green-400">
            <span className="relative flex size-2">
                <span className="absolute inline-flex size-full animate-ping rounded-full bg-green-500 opacity-75" />
                <span className="relative inline-flex size-2 rounded-full bg-green-500" />
            </span>
            Live
        </span>
    );
}
