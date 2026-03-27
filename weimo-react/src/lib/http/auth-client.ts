"use client";

import axios from "axios";

import { API_BASE_URL } from "@/lib/constants";

export const authClient = axios.create({
  baseURL: API_BASE_URL,
  withCredentials: true,
});
