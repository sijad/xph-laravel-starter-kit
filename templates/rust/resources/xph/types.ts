/** What a page with a form gets back after the form was submitted. */
export interface FormState {
    /** The messages of each invalid field. */
    errors: Record<string, string[]>;
    /** What the user typed, without passwords. */
    old: Record<string, string>;
    /** The flashed `status`, such as `verification-link-sent`. */
    status?: string;
}

export interface User {
    name: string;
    email: string;
    initials: string;
    verified: boolean;
}

/** What an authenticator app needs to be paired. */
export interface TwoFactorSetup {
    /** An SVG. */
    qrCode: string;
    key: string;
}
