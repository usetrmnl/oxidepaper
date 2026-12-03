import { Badge, Button, Card, Heading, Table, Text } from '@fluxui-dev/react';
import { PlusIcon, RectangleStackIcon } from '@heroicons/react/24/outline';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import AppLayout from '@/layouts/AppLayout';
import { timeAgo } from '@/types/device';
import { strategyLabels, type Screen } from '@/types/screen';

export default function Index({ screens }: { screens: Screen[] }) {
    return (
        <div className="space-y-6">
            <div className="flex items-center gap-3">
                <Heading size="xl" level={1}>
                    Screens
                </Heading>
                <div className="flex-1" />
                <Button variant="primary" icon={PlusIcon} href="/screens/create">
                    New screen
                </Button>
            </div>

            {screens.length === 0 ? (
                <Card className="flex flex-col items-center gap-3 py-12 text-center">
                    <RectangleStackIcon className="size-10 text-zinc-400" />
                    <Heading>No screens yet</Heading>
                    <Text variant="subtle">Install a recipe from the TRMNL catalog or push your own with trmnlp.</Text>
                    <Button icon={PlusIcon} href="/screens/create">
                        New screen
                    </Button>
                </Card>
            ) : (
                <Table>
                    <Table.Columns>
                        <Table.Column>Name</Table.Column>
                        <Table.Column>Source</Table.Column>
                        <Table.Column>Data</Table.Column>
                        <Table.Column>Playlists</Table.Column>
                        <Table.Column>Updated</Table.Column>
                    </Table.Columns>
                    <Table.Rows>
                        {screens.map((screen) => (
                            <Table.Row key={screen.id}>
                                <Table.Cell variant="strong">
                                    <Link
                                        href={`/screens/${screen.id}`}
                                        className="flex items-center gap-2 hover:underline"
                                    >
                                        {screen.icon_url && <img src={screen.icon_url} alt="" className="size-5" />}
                                        {screen.name}
                                    </Link>
                                </Table.Cell>
                                <Table.Cell>
                                    <Badge size="sm">{screen.catalog_id ? 'TRMNL catalog' : 'trmnlp'}</Badge>
                                </Table.Cell>
                                <Table.Cell>{strategyLabels[screen.data_strategy]}</Table.Cell>
                                <Table.Cell>{screen.slots_count ?? 0}</Table.Cell>
                                <Table.Cell>{timeAgo(screen.updated_at)}</Table.Cell>
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}
        </div>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
