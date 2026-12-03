import { Button, Card, Heading, Text } from '@fluxui-dev/react';
import { TrmnlIcon } from '@/components/TrmnlIcon';
import { Link, usePoll } from '@inertiajs/react';
import type { ReactNode } from 'react';
import DeviceScreen from '@/components/DeviceScreen';
import AppLayout from '@/layouts/AppLayout';
import { deviceName, timeAgo, type Device } from '@/types/device';

interface Props {
    devices: { device: Device; image_url: string | null }[];
}

export default function Dashboard({ devices }: Props) {
    usePoll(30_000, { only: ['devices'] });

    return (
        <div className="space-y-6">
            <Heading size="xl" level={1}>
                Dashboard
            </Heading>

            {devices.length === 0 ? (
                <Card className="flex flex-col items-center gap-3 py-12 text-center">
                    <TrmnlIcon className="size-10 text-zinc-400" />
                    <Heading>No devices yet</Heading>
                    <Text variant="subtle">Approved devices show their current screen here.</Text>
                    <Button href="/devices">Go to devices</Button>
                </Card>
            ) : (
                <div className="grid gap-6 sm:grid-cols-2">
                    {devices.map(({ device, image_url }) => (
                        <Link key={device.id} href={`/devices/${device.id}`} className="group space-y-2">
                            <DeviceScreen device={device} imageUrl={image_url} />
                            <div className="flex items-baseline justify-between gap-4">
                                <Text variant="strong" className="truncate group-hover:underline">
                                    {deviceName(device)}
                                </Text>
                                <Text size="sm" variant="subtle" className="shrink-0">
                                    Last seen {timeAgo(device.last_refreshed_at)}
                                </Text>
                            </div>
                        </Link>
                    ))}
                </div>
            )}
        </div>
    );
}

Dashboard.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
