# cinis-http-core

## Description

`cinis-http-core` provides core types and functionality for working with HTTP, with a primary focus on **HTTP/1.1**.

The crate exposes common HTTP types, including:

- `Request` and `Response`
- `Method` and `StatusCode`
- HTTP headers and related types
- Other utilities for handling HTTP messages

## Goal

The goal of this crate is to provide reusable HTTP/1.1 types and functionality that can be shared across projects without introducing unnecessary complexity or dependencies.

The crate focuses on core HTTP functionality rather than providing a complete HTTP implementation.

## Compatibility

The crate also contains some types related to HTTP/2 and HTTP/3. Their presence is unintentional, as the crate is designed around HTTP/1.1.

These types are retained for backward compatibility and will not be removed.