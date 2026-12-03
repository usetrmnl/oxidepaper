import { Button, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { Form } from '@inertiajs/react';
import { OxidePaperLogo } from '@/components/OxidePaperBrand';

export default function ConfirmPassword() {
    return (
        <div className="flex min-h-dvh items-center justify-center bg-zinc-50 p-6 text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100">
            <Card className="w-full max-w-sm space-y-6">
                <div className="flex flex-col items-center gap-3 text-center">
                    <OxidePaperLogo className="size-10" />
                    <Heading size="lg" level={1}>
                        Confirm your password
                    </Heading>
                    <Text variant="subtle">This is a sensitive area. Enter the admin password to continue.</Text>
                </div>
                <Form action="/confirm-password" method="post" resetOnError className="space-y-4">
                    {({ processing, errors }) => (
                        <>
                            <Input
                                type="password"
                                name="password"
                                label="Password"
                                autoComplete="current-password"
                                autoFocus
                                error={errors.password}
                            />
                            <Button type="submit" variant="primary" loading={processing} className="w-full">
                                Confirm
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
        </div>
    );
}
