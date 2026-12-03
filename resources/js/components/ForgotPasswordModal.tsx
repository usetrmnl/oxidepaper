import { Button, Heading, Modal, Text } from '@fluxui-dev/react';
import CopyableCommand from '@/components/CopyableCommand';

export type DeployVariant = 'docker' | 'binary';

/** How to regain access: the password can only be reset by someone with access to the server. */
export default function ForgotPasswordModal({ variant }: { variant: DeployVariant }) {
    return (
        <Modal name="forgot-password" className="w-full max-w-lg">
            <div className="space-y-6">
                <div>
                    <Heading size="lg">Reset the password</Heading>
                    <Text className="mt-1">
                        For security, the password can only be reset on the server that runs OxidePaper. Run this
                        command there and choose a new password.
                    </Text>
                </div>

                {variant === 'docker' ? (
                    <div className="space-y-2">
                        <Text variant="subtle">In the folder with OxidePaper’s compose.yaml:</Text>
                        <CopyableCommand>docker compose run --rm app password:reset</CopyableCommand>
                    </div>
                ) : (
                    <div className="space-y-2">
                        <CopyableCommand>oxidepaper password:reset</CopyableCommand>
                        <Text variant="subtle" size="sm">
                            From a source checkout, run <code className="font-mono">cargo run -- password:reset</code>{' '}
                            instead.
                        </Text>
                    </div>
                )}

                <Text variant="subtle">
                    This also turns off two-factor authentication, so you can log in even if you lost your
                    authenticator. Turn it on again under Settings → Security.
                </Text>

                <div className="flex justify-end">
                    <Modal.Close>
                        <Button variant="primary">Done</Button>
                    </Modal.Close>
                </div>
            </div>
        </Modal>
    );
}
