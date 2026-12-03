import { Badge, Button, Dropdown, Heading, Modal, modal, Text } from '@fluxui-dev/react';
import { ClockIcon, EllipsisVerticalIcon, PencilSquareIcon, PlusIcon, TrashIcon } from '@heroicons/react/24/outline';
import { Bars2Icon } from '@heroicons/react/20/solid';
import { Link, router } from '@inertiajs/react';
import { useState, type DragEvent, type ReactNode } from 'react';
import AddScreenModal from '@/components/AddScreenModal';
import AddToPlaylistModal from '@/components/AddToPlaylistModal';
import DeviceScreen from '@/components/DeviceScreen';
import PlaylistItemModal from '@/components/PlaylistItemModal';
import AppLayout from '@/layouts/AppLayout';
import DeviceLayout from '@/layouts/DeviceLayout';
import { BatteryStatus, WifiStatus } from '@/components/DeviceSignal';
import { deviceName, timeAgo, type Device } from '@/types/device';
import { durationLabel, scheduleRuleLabel, type PlaylistItem, type ScreenOption } from '@/types/screen';

interface Props {
    device: Device;
    playlist_items: PlaylistItem[];
    available_screens: ScreenOption[];
    up_next: number | null;
    current_image_url: string | null;
}

export default function Show({ device, playlist_items, available_screens, up_next, current_image_url }: Props) {
    return (
        <DeviceLayout device={device}>
            <div className="grid gap-8 lg:grid-cols-[3fr_2fr]">
                <DeviceScreen device={device} imageUrl={current_image_url} />
                <DeviceStatus device={device} />
            </div>

            <Playlist device={device} items={playlist_items} upNext={up_next} />
            <PlaylistItemModal device={device} screens={available_screens} />
            <AddScreenModal device={device} availableScreens={available_screens} />
            <AddToPlaylistModal
                devices={[device]}
                screens={available_screens}
                title="Add a mashup"
                description="Show several screens at once, each in its own part of the display."
                initialLayout="1Lx1R"
                initialSlots={[
                    { screen_id: null, cell: null },
                    { screen_id: null, cell: null },
                ]}
            />
        </DeviceLayout>
    );
}

Show.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function DeviceStatus({ device }: { device: Device }) {
    const details: [string, ReactNode][] = [
        ['Special function', device.special_function.replaceAll('_', ' ')],
        ['Refresh rate', `${Math.round(device.default_refresh_interval / 60)} min`],
        ['Battery', <BatteryStatus volts={device.last_battery_voltage} />],
        ['WiFi signal', <WifiStatus rssi={device.last_rssi_level} />],
        ['Firmware', device.last_firmware_version ?? '—'],
    ];

    return (
        <div className="space-y-4">
            {device.last_refreshed_at ? (
                <div>
                    <Heading size="xl" className="text-2xl font-bold">
                        Last seen {timeAgo(device.last_refreshed_at)}
                    </Heading>
                    <Text variant="subtle">
                        Polling every {Math.round(device.default_refresh_interval / 60)} minutes.
                    </Text>
                </div>
            ) : (
                <div>
                    <Heading size="xl" className="text-2xl font-bold">
                        Waiting for {deviceName(device)}'s first poll
                    </Heading>
                    <Text variant="subtle">{deviceName(device)} is registered and has not called in yet.</Text>
                </div>
            )}

            <dl className="divide-y divide-zinc-200 border-t-2 border-zinc-900 dark:divide-zinc-700 dark:border-zinc-100">
                {details.map(([label, value]) => (
                    <div key={label} className="flex justify-between gap-4 py-2.5">
                        <dt>
                            <Text variant="subtle">{label}</Text>
                        </dt>
                        <dd>
                            <Text className="text-right font-mono">{value}</Text>
                        </dd>
                    </div>
                ))}
            </dl>
        </div>
    );
}

function Playlist({ device, items, upNext }: { device: Device; items: PlaylistItem[]; upNext: number | null }) {
    const [order, setOrder] = useState(items);
    const [dragging, setDragging] = useState<number | null>(null);
    const [synced, setSynced] = useState(items);

    if (synced !== items) {
        setSynced(items);
        setOrder(items);
    }

    const moveOver = (event: DragEvent, index: number) => {
        event.preventDefault();
        if (dragging === null || dragging === index) {
            return;
        }

        const next = [...order];
        const [moved] = next.splice(dragging, 1);
        next.splice(index, 0, moved);
        setOrder(next);
        setDragging(index);
    };

    const save = () => {
        setDragging(null);
        if (order.map((item) => item.id).join() === items.map((item) => item.id).join()) {
            return;
        }

        router.put(
            `/devices/${device.id}/playlist-order`,
            { playlist_item_ids: order.map((item) => item.id) },
            { preserveScroll: true, onError: () => setOrder(items) },
        );
    };

    return (
        <section className="space-y-3">
            <div className="flex items-center justify-between gap-4">
                <Heading size="lg" level={2} className="text-xl font-bold">
                    Playlist
                </Heading>
                <Modal.Trigger name="add-screen">
                    <Button variant="primary" icon={PlusIcon}>
                        Add Screen
                    </Button>
                </Modal.Trigger>
            </div>

            {order.length === 0 ? (
                <div className="border-t-2 border-zinc-900 py-8 text-center dark:border-zinc-100">
                    <Text variant="subtle">
                        No screens yet. {deviceName(device)} shows the welcome screen until you add one.
                    </Text>
                </div>
            ) : (
                <ol className="divide-y divide-zinc-200 border-t-2 border-zinc-900 dark:divide-zinc-700 dark:border-zinc-100">
                    {order.map((item, index) => (
                        <li
                            key={item.id}
                            draggable
                            onDragStart={() => setDragging(index)}
                            onDragOver={(event) => moveOver(event, index)}
                            onDragEnd={save}
                            className={`flex items-center gap-4 py-3 ${dragging === index ? 'opacity-50' : ''}`}
                        >
                            <Bars2Icon className="size-4 shrink-0 cursor-grab text-zinc-400" aria-hidden />
                            <Text className="w-5 shrink-0 font-mono">{index + 1}</Text>
                            <Thumbnail item={item} />
                            <div className="min-w-0 flex-1">
                                <Text variant="strong" className="truncate">
                                    {item.screens.map((screen, i) => (
                                        <span key={i}>
                                            {i > 0 && <span className="text-zinc-400"> | </span>}
                                            <Link href={`/screens/${screen.id}`} className="hover:underline">
                                                {screen.name}
                                            </Link>
                                        </span>
                                    ))}
                                </Text>
                                <Text size="sm" variant="subtle" className="truncate">
                                    {[durationLabel(item.duration), ...item.schedule.map(scheduleRuleLabel)].join(
                                        ' · ',
                                    )}
                                </Text>
                            </div>
                            {item.layout !== '1x1' && (
                                <Badge size="sm" className="max-sm:hidden">
                                    Mashup {item.layout}
                                </Badge>
                            )}
                            {items[upNext ?? -1]?.id === item.id && <Badge size="sm">Up next</Badge>}
                            <ItemActions device={device} item={item} />
                        </li>
                    ))}
                </ol>
            )}
        </section>
    );
}

function Thumbnail({ item }: { item: PlaylistItem }) {
    return (
        <div className="aspect-5/3 w-20 shrink-0 overflow-hidden rounded-sm border border-zinc-300 bg-white dark:border-zinc-600">
            {item.image_url ? (
                <img src={item.image_url} alt="" className="size-full object-cover" />
            ) : (
                <div className="size-full bg-[repeating-conic-gradient(#d4d4d8_0_25%,#fff_0_50%)] bg-size-[8px_8px]" />
            )}
        </div>
    );
}

function ItemActions({ device, item }: { device: Device; item: PlaylistItem }) {
    return (
        <Dropdown align="end">
            <Dropdown.Trigger>
                <Button variant="ghost" size="sm" icon={EllipsisVerticalIcon} aria-label={`Actions for ${item.name}`} />
            </Dropdown.Trigger>
            <Dropdown.Menu>
                <Dropdown.Item icon={ClockIcon} onClick={() => modal('playlist-item').open(item)}>
                    Layout, duration &amp; schedule
                </Dropdown.Item>
                {item.layout === '1x1' && (
                    <Dropdown.Item icon={PencilSquareIcon} href={`/screens/${item.screens[0].id}`}>
                        Edit screen
                    </Dropdown.Item>
                )}
                <Dropdown.Item
                    icon={TrashIcon}
                    variant="danger"
                    onClick={() =>
                        router.delete(`/devices/${device.id}/playlist-items/${item.id}`, { preserveScroll: true })
                    }
                >
                    Remove from device
                </Dropdown.Item>
            </Dropdown.Menu>
        </Dropdown>
    );
}
