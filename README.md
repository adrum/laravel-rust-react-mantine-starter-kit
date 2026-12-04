# Laravel for Rust + React (Mantine) Starter Kit

## Introduction

A React starter kit for [Laravel for Rust](https://laravel.com/rust/docs), built on the official [`laravel/rust`](https://github.com/laravel/rust) application template, with a React frontend using [Inertia](https://inertiajs.com).

Inertia allows you to build modern, single-page React applications using classic server-side routing and handlers. This lets you enjoy the frontend power of React combined with the backend productivity of Laravel for Rust and lightning-fast Vite compilation.

This starter kit utilizes React 19, TypeScript, Tailwind, and the [Mantine](https://mantine.dev) component library. It includes login, registration, password reset, email verification, password confirmation, two-factor authentication, and profile, security, and appearance settings.

## Getting Started

You will need Rust 1.99 or later, Node.js, and a PostgreSQL database.

```bash
git clone https://github.com/adrum/laravel-rust-react-mantine-starter-kit.git example-app
cd example-app

cp .env.example .env
cargo run -- key:generate
cargo run -- migrate

npm install
npm run dev
```

Set `DATABASE_URL` in `.env` to your database before running the migrations. Run the tests with `cargo test`.

## Documentation

Documentation for Laravel for Rust can be found on the [Laravel website](https://laravel.com/rust/docs). This project is not an official Laravel starter kit.

## Other Starter Kits

Check out my other Laravel starter kits:

- [Laravel React (Mantine) Starter Kit](https://github.com/adrum/laravel-react-mantine-starter-kit): The official Laravel React starter kit, with [Mantine](https://mantine.dev) in place of shadcn/ui.
- [Laravel Go + React (Mantine) Starter Kit](https://github.com/adrum/laravel-go-react-mantine-starter-kit): [Laravel for Go](https://laravel.com/go/docs) and Inertia with [Mantine](https://mantine.dev).
- [Laravel Jetstream + React (TypeScript) Starter Kit](https://github.com/adrum/laravel-jetstream-react-typescript): Jetstream and Inertia with [HeadlessUI](https://headlessui.com), the closest match to what Jetstream generates.
- [Laravel Jetstream + React (Mantine) Starter Kit](https://github.com/adrum/laravel-jetstream-react-mantine): Jetstream and Inertia with [Mantine](https://mantine.dev).
- [Laravel Jetstream + React (shadcn/ui) Starter Kit](https://github.com/adrum/laravel-jetstream-react-shadcn): Jetstream and Inertia with [shadcn/ui](https://ui.shadcn.com).

## License

The Laravel for Rust + React (Mantine) starter kit is open-sourced software licensed under the MIT license.
