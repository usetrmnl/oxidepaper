import { Button, Callout, Card, Heading, Input, Table, Text } from '@fluxui-dev/react';
import { KeyIcon, TrashIcon } from '@heroicons/react/24/outline';
import { Form, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import TrmnlpInstructions from '@/components/TrmnlpInstructions';
import AppLayout from '@/layouts/AppLayout';
import SettingsLayout from '@/layouts/SettingsLayout';
import { timeAgo } from '@/types/device';

interface Token {
    id: number;
    name: string;
    last_used_at: string | null;
    created_at: string;
}

interface Props {
    tokens: Token[];
    server_url: string;
}

export default function ApiTokens({ tokens, server_url }: Props) {
    const { token } = usePage().flash;

    return (
        <div className="max-w-4xl space-y-8">
            <div>
                <Heading level={2}>API tokens</Heading>
                <Text variant="subtle">Tokens let tools like trmnlp push and pull recipes on this server.</Text>
            </div>

            {typeof token === 'string' && (
                <Callout icon={KeyIcon} color="green">
                    <Callout.Heading>Copy your new token now. It won’t be shown again.</Callout.Heading>
                    <Callout.Text>
                        <code className="font-mono break-all select-all">{token}</code>
                    </Callout.Text>
                </Callout>
            )}

            <Form action="/settings/api-tokens" method="post" resetOnSuccess className="flex items-end gap-2">
                {({ processing, errors }) => (
                    <>
                        <Input
                            name="name"
                            label="Token name"
                            placeholder="e.g. trmnlp"
                            error={errors.name}
                            className="flex-1"
                        />
                        <Button type="submit" variant="primary" loading={processing}>
                            Create token
                        </Button>
                    </>
                )}
            </Form>

            {tokens.length > 0 && (
                <Table>
                    <Table.Columns>
                        <Table.Column>Name</Table.Column>
                        <Table.Column>Created</Table.Column>
                        <Table.Column>Last used</Table.Column>
                        <Table.Column />
                    </Table.Columns>
                    <Table.Rows>
                        {tokens.map((item) => (
                            <Table.Row key={item.id}>
                                <Table.Cell variant="strong">{item.name}</Table.Cell>
                                <Table.Cell>{timeAgo(item.created_at)}</Table.Cell>
                                <Table.Cell>{item.last_used_at ? timeAgo(item.last_used_at) : 'Never'}</Table.Cell>
                                <Table.Cell className="text-right">
                                    <Button
                                        size="sm"
                                        variant="ghost"
                                        icon={TrashIcon}
                                        aria-label={`Revoke ${item.name}`}
                                        onClick={() =>
                                            router.delete(`/settings/api-tokens/${item.id}`, { preserveScroll: true })
                                        }
                                    />
                                </Table.Cell>
                            </Table.Row>
                        ))}
                    </Table.Rows>
                </Table>
            )}

            <Card className="space-y-6">
                <Heading size="lg">Use a token with trmnlp</Heading>
                <TrmnlpInstructions serverUrl={server_url} />
            </Card>
        </div>
    );
}

ApiTokens.layout = (page: ReactNode) => (
    <AppLayout>
        <SettingsLayout>{page}</SettingsLayout>
    </AppLayout>
);
