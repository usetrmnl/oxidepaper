import { Button, Callout, Card, Field, Heading, Input, Link, Modal, Text } from '@fluxui-dev/react';
import { Form, usePage } from '@inertiajs/react';
import ForgotPasswordModal, { type DeployVariant } from '@/components/ForgotPasswordModal';
import { OxidePaperLogo } from '@/components/OxidePaperBrand';

export default function Login() {
    const { status, deploy_variant } = usePage<{ status: string | null; deploy_variant: DeployVariant }>().props;

    return (
        <div className="flex min-h-dvh items-center justify-center bg-zinc-50 p-6 text-zinc-900 dark:bg-zinc-900 dark:text-zinc-100">
            <Card className="w-full max-w-sm space-y-6">
                <div className="flex flex-col items-center gap-3 text-center">
                    <OxidePaperLogo className="size-10" />
                    <Heading size="lg" level={1}>
                        Log in to OxidePaper
                    </Heading>
                    <Text variant="subtle">Enter the admin password.</Text>
                </div>
                {status && (
                    <Callout color="amber">
                        <Callout.Text>{status}</Callout.Text>
                    </Callout>
                )}
                <Form action="/login" method="post" resetOnError className="space-y-4">
                    {({ processing, errors }) => (
                        <>
                            <Field error={errors.password ?? errors.email}>
                                <Field.Label
                                    trailing={
                                        <Modal.Trigger name="forgot-password">
                                            <Link
                                                variant="subtle"
                                                render={<button type="button" />}
                                                className="text-sm"
                                            >
                                                Forgot password?
                                            </Link>
                                        </Modal.Trigger>
                                    }
                                >
                                    Password
                                </Field.Label>
                                <Input type="password" name="password" autoComplete="current-password" autoFocus />
                                <Field.Error />
                            </Field>
                            <Button type="submit" variant="primary" loading={processing} className="w-full">
                                Log in
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
            <ForgotPasswordModal variant={deploy_variant} />
        </div>
    );
}
